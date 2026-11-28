//! Pure-Rust Harness, Loop, and Graph state machine with zero external dependencies.

use crate::json::JsonValue;
use crate::tools::is_sensitive_path;
use std::fs;
use std::path::Path;

/// Machine-checked contract defining goal, constraints, mutable files, and done criteria.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskContract {
    pub goal: String,
    pub constraints: Vec<String>,
    pub files_to_change: Vec<String>,
    pub test_first: Option<String>,
    pub done_when: Vec<String>,
}

impl TaskContract {
    pub fn validate(&self) -> Result<(), String> {
        if self.goal.trim().is_empty() {
            return Err("contract goal must not be empty".to_string());
        }
        if self.done_when.is_empty() || self.done_when.iter().all(|s| s.trim().is_empty()) {
            return Err("contract done_when must contain at least one criterion".to_string());
        }
        for raw in &self.files_to_change {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err("contract files_to_change must not contain empty entries".to_string());
            }
            let p = Path::new(trimmed);
            if p.is_absolute()
                || p.components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                return Err(format!(
                    "contract file path '{trimmed}' escapes repository root"
                ));
            }
            if is_sensitive_path(p) {
                return Err(format!(
                    "contract refuses mutable access to sensitive path '{trimmed}'"
                ));
            }
        }
        Ok(())
    }

    pub fn to_json_value(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("goal", JsonValue::Str(self.goal.clone())),
            (
                "constraints",
                JsonValue::Arr(self.constraints.iter().cloned().map(JsonValue::Str).collect()),
            ),
            (
                "files_to_change",
                JsonValue::Arr(
                    self.files_to_change
                        .iter()
                        .cloned()
                        .map(JsonValue::Str)
                        .collect(),
                ),
            ),
            (
                "test_first",
                match &self.test_first {
                    Some(t) => JsonValue::Str(t.clone()),
                    None => JsonValue::Null,
                },
            ),
            (
                "done_when",
                JsonValue::Arr(self.done_when.iter().cloned().map(JsonValue::Str).collect()),
            ),
        ])
    }

    pub fn from_json_value(v: &JsonValue) -> Result<Self, String> {
        let str_vec = |key: &str| -> Vec<String> {
            v.get(key)
                .and_then(|a| a.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(ToString::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        Ok(Self {
            goal: v
                .get("goal")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            constraints: str_vec("constraints"),
            files_to_change: str_vec("files_to_change"),
            test_first: v
                .get("test_first")
                .and_then(|x| x.as_str())
                .map(ToString::to_string),
            done_when: str_vec("done_when"),
        })
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum LoopExit {
    Continue,
    Success,
    BudgetExhausted,
    Stalled,
    Oscillating,
}

impl LoopExit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Continue => "continue",
            Self::Success => "success",
            Self::BudgetExhausted => "budget_exhausted",
            Self::Stalled => "stalled",
            Self::Oscillating => "oscillating",
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GraphNode {
    Plan,
    Implement,
    Verify,
    Review,
    HumanGate,
    Complete,
    Escalate,
}

impl GraphNode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Implement => "implement",
            Self::Verify => "verify",
            Self::Review => "review",
            Self::HumanGate => "human_gate",
            Self::Complete => "complete",
            Self::Escalate => "escalate",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim() {
            "plan" => Self::Plan,
            "implement" => Self::Implement,
            "verify" => Self::Verify,
            "review" => Self::Review,
            "human_gate" => Self::HumanGate,
            "complete" => Self::Complete,
            "escalate" => Self::Escalate,
            _ => Self::Plan,
        }
    }
}

/// Durable harness state stored outside model context windows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarnessState {
    pub task_id: String,
    pub node: GraphNode,
    pub attempt: u32,
    pub max_attempts: u32,
    pub stall_window: usize,
    pub fail_counts: Vec<u32>,
    pub decisions: Vec<String>,
    pub rejected: Vec<String>,
    pub contract: TaskContract,
}

impl HarnessState {
    pub fn idle() -> Self {
        Self {
            task_id: "default".to_string(),
            node: GraphNode::Plan,
            attempt: 0,
            max_attempts: 5,
            stall_window: 3,
            fail_counts: Vec::new(),
            decisions: Vec::new(),
            rejected: Vec::new(),
            contract: TaskContract {
                goal: String::new(),
                constraints: Vec::new(),
                files_to_change: Vec::new(),
                test_first: None,
                done_when: Vec::new(),
            },
        }
    }

    pub fn prompt_prefix(&self) -> String {
        if self.contract.goal.trim().is_empty() {
            return String::new();
        }
        let mut parts = vec![format!("[Contract Goal] {}", self.contract.goal.trim())];
        if !self.contract.done_when.is_empty() {
            parts.push(format!("[Done When] {}", self.contract.done_when.join(" | ")));
        }
        if !self.rejected.is_empty() {
            parts.push(format!(
                "[Rejected Approaches - Do Not Repeat] {}",
                self.rejected.join(" | ")
            ));
        }
        parts.join(" ")
    }

    pub fn new(task_id: impl Into<String>, contract: TaskContract) -> Result<Self, String> {
        contract.validate()?;
        Ok(Self {
            task_id: task_id.into(),
            node: GraphNode::Implement,
            attempt: 0,
            max_attempts: 5,
            stall_window: 3,
            fail_counts: Vec::new(),
            decisions: Vec::new(),
            rejected: Vec::new(),
            contract,
        })
    }

    pub fn add_decision(&mut self, note: impl Into<String>) {
        let s = note.into().trim().to_string();
        if !s.is_empty() && !self.decisions.iter().any(|x| x == &s) {
            self.decisions.push(s);
        }
    }

    pub fn add_rejected(&mut self, reason: impl Into<String>) {
        let s = reason.into().trim().to_string();
        if !s.is_empty() && !self.rejected.iter().any(|x| x == &s) {
            self.rejected.push(s);
        }
    }

    pub fn check_diff_against_contract(
        &self,
        changed_files: &[String],
        protected_tests: &[String],
    ) -> Vec<String> {
        let mut violations = Vec::new();
        for f in changed_files {
            if is_sensitive_path(Path::new(f)) {
                violations.push(format!("diff touches sensitive secret file: {f}"));
                continue;
            }
            if protected_tests.iter().any(|p| p == f) {
                violations.push(format!("diff modifies protected existing test: {f}"));
                continue;
            }
            if !self.contract.files_to_change.is_empty()
                && !self.contract.files_to_change.iter().any(|allowed| allowed == f)
            {
                violations.push(format!("diff touches file outside contract: {f}"));
            }
        }
        violations
    }

    /// Evaluate a deterministic verification round, updating graph node and returning exit + violations.
    pub fn record_verify_round(
        &mut self,
        failed_checks: u32,
        changed_files: &[String],
        protected_tests: &[String],
    ) -> (LoopExit, Vec<String>) {
        let violations = self.check_diff_against_contract(changed_files, protected_tests);
        let total = failed_checks.saturating_add(violations.len() as u32);
        self.fail_counts.push(total);
        self.attempt = self.attempt.saturating_add(1);

        if total == 0 {
            self.node = GraphNode::Review;
            return (LoopExit::Success, violations);
        }

        let w = self.stall_window.max(2);
        if self.fail_counts.len() >= w {
            let slice = &self.fail_counts[self.fail_counts.len() - w..];
            let non_decreasing = slice.windows(2).all(|pair| pair[1] >= pair[0]);
            if non_decreasing {
                let strictly_rising = slice.windows(2).all(|pair| pair[1] > pair[0]);
                self.node = GraphNode::Escalate;
                let exit = if strictly_rising {
                    LoopExit::Oscillating
                } else {
                    LoopExit::Stalled
                };
                return (exit, violations);
            }
        }

        if self.attempt >= self.max_attempts {
            self.node = GraphNode::Escalate;
            return (LoopExit::BudgetExhausted, violations);
        }

        self.node = GraphNode::Implement;
        (LoopExit::Continue, violations)
    }

    pub fn to_json_value(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("task_id", JsonValue::Str(self.task_id.clone())),
            ("node", JsonValue::Str(self.node.as_str().to_string())),
            ("attempt", JsonValue::Int(i64::from(self.attempt))),
            ("max_attempts", JsonValue::Int(i64::from(self.max_attempts))),
            ("stall_window", JsonValue::Int(self.stall_window as i64)),
            (
                "fail_counts",
                JsonValue::Arr(
                    self.fail_counts
                        .iter()
                        .map(|n| JsonValue::Int(i64::from(*n)))
                        .collect(),
                ),
            ),
            (
                "decisions",
                JsonValue::Arr(self.decisions.iter().cloned().map(JsonValue::Str).collect()),
            ),
            (
                "rejected",
                JsonValue::Arr(self.rejected.iter().cloned().map(JsonValue::Str).collect()),
            ),
            ("contract", self.contract.to_json_value()),
        ])
    }

    pub fn from_json_value(v: &JsonValue) -> Result<Self, String> {
        let str_vec = |key: &str| -> Vec<String> {
            v.get(key)
                .and_then(|a| a.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(ToString::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let contract = v
            .get("contract")
            .ok_or_else(|| "missing contract field".to_string())
            .and_then(TaskContract::from_json_value)?;
        let fail_counts = v
            .get("fail_counts")
            .and_then(|a| a.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_u64().and_then(|u| u32::try_from(u).ok()))
                    .collect()
            })
            .unwrap_or_default();

        Ok(Self {
            task_id: v
                .get("task_id")
                .and_then(|x| x.as_str())
                .unwrap_or("task")
                .to_string(),
            node: GraphNode::parse(v.get("node").and_then(|x| x.as_str()).unwrap_or("plan")),
            attempt: v.get("attempt").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
            max_attempts: v
                .get("max_attempts")
                .and_then(|x| x.as_u64())
                .unwrap_or(5) as u32,
            stall_window: v
                .get("stall_window")
                .and_then(|x| x.as_u64())
                .unwrap_or(3) as usize,
            fail_counts,
            decisions: str_vec("decisions"),
            rejected: str_vec("rejected"),
            contract,
        })
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        let encoded = self.to_json_value().to_json_string();
        crate::memory::write_private_atomic(path, encoded.as_bytes())
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("failed reading {}: {e}", path.display()))?;
        let val = JsonValue::parse(&raw).map_err(|e| format!("invalid harness JSON: {e:?}"))?;
        Self::from_json_value(&val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_contract() -> TaskContract {
        TaskContract {
            goal: "Normalize uppercase emails in login".to_string(),
            constraints: vec!["No schema migrations".to_string()],
            files_to_change: vec![
                "src/auth/service.rs".to_string(),
                "tests/login_upper.rs".to_string(),
            ],
            test_first: Some("login_accepts_uppercase_email".to_string()),
            done_when: vec!["cargo test passes".to_string()],
        }
    }

    #[test]
    fn contract_validation_blocks_traversal_and_secrets() {
        let mut bad = sample_contract();
        bad.files_to_change = vec!["../outside.rs".to_string()];
        assert!(bad.validate().is_err());

        let mut sec = sample_contract();
        sec.files_to_change = vec![".env.production".to_string()];
        assert!(sec.validate().is_err());

        let mut empty_goal = sample_contract();
        empty_goal.goal = "   ".to_string();
        assert!(empty_goal.validate().is_err());

        assert!(sample_contract().validate().is_ok());
    }

    #[test]
    fn loop_stall_and_budget_exits_converge_honestly() {
        let mut st = HarnessState::new("issue-412", sample_contract()).unwrap();
        st.max_attempts = 10;
        let changed = vec!["src/auth/service.rs".to_string()];
        let prot = vec!["tests/existing_auth.rs".to_string()];

        assert_eq!(st.record_verify_round(12, &changed, &prot).0, LoopExit::Continue);
        assert_eq!(st.record_verify_round(7, &changed, &prot).0, LoopExit::Continue);
        assert_eq!(st.record_verify_round(4, &changed, &prot).0, LoopExit::Continue);
        assert_eq!(st.record_verify_round(4, &changed, &prot).0, LoopExit::Continue);

        // Third consecutive round without reduction (`4 -> 4 -> 4`) triggers Stalled -> Escalate.
        let (exit, _) = st.record_verify_round(4, &changed, &prot);
        assert_eq!(exit, LoopExit::Stalled);
        assert_eq!(st.node, GraphNode::Escalate);

        // Budget exhaustion also transitions cleanly to Escalate.
        let mut budget = HarnessState::new("issue-413", sample_contract()).unwrap();
        budget.max_attempts = 2;
        assert_eq!(budget.record_verify_round(5, &changed, &prot).0, LoopExit::Continue);
        assert_eq!(
            budget.record_verify_round(2, &changed, &prot).0,
            LoopExit::BudgetExhausted
        );
        assert_eq!(budget.node, GraphNode::Escalate);
    }

    #[test]
    fn diff_gate_blocks_out_of_contract_and_reward_hacking_test_edits() {
        let mut st = HarnessState::new("issue-414", sample_contract()).unwrap();
        let prot = vec!["tests/existing_auth.rs".to_string()];
        let bad_diff = vec![
            "src/billing/invoice.rs".to_string(),
            "tests/existing_auth.rs".to_string(),
        ];
        let (exit, violations) = st.record_verify_round(0, &bad_diff, &prot);
        assert_eq!(exit, LoopExit::Continue);
        assert_eq!(violations.len(), 2);
        assert!(violations[0].contains("outside contract"));
        assert!(violations[1].contains("protected existing test"));
    }

    #[test]
    fn durable_state_preserves_rejected_decisions_across_reloads() {
        let mut st = HarnessState::new("issue-415", sample_contract()).unwrap();
        st.add_decision("Lowercase in AuthService");
        st.add_rejected("DB migration lowercase (constraint: no schema changes)");
        st.add_rejected("DB migration lowercase (constraint: no schema changes)");
        assert_eq!(st.rejected.len(), 1);

        let path = std::env::temp_dir().join(format!(
            "aristotele_harness_{}.json",
            std::process::id()
        ));
        st.save_to_file(&path).unwrap();
        let loaded = HarnessState::load_from_file(&path).unwrap();
        assert_eq!(loaded, st);
        let _ = fs::remove_file(&path);
    }
}
