### Verification Receipt: `8b-is/aristotele` (`AristoteleHybridMoE`)

- Status: **PASS** (5/5 checks passed)
- Verified UTC: `2026-11-28T18:00:00Z`

| Check | Category | Observed | Gate | Result | Detail |
|---|---|---|---|---|---|
| `aristotele_mtk_trajectory` | `completeness` | `0.0` | `== 0.0` | **PASS** | 31-point Tsit5 trajectory over AristoteleHybridMoE (.dyad -> MTK) |
| `hybrid_tier_flow_conservation` | `conservation` | `0.0` | `<= 1.0e-12` | **PASS** | q_in == q_engram + q_nano + q_maple + q_cloud (4 tiers) |
| `f_toss_schedule_monotone` | `monotonicity` | `0.0` | `<= 0.0` | **PASS** | F_TOSS = [8,7,6,5,4,4,3,2,1] non-increasing active retention factor |
| `maple_20b_a1b_sparsity` | `architecture` | `0.96875` | `== 0.96875` | **PASS** | 8/256 active experts = 96.875% sparsity; pack5(1.60) < TQ1_0(1.6875) < TQ2_0(2.0625) bpw |
| `forwarddiff_privacy_sensitivity` | `sensitivity` | `0.0008` | `> 0.0` | **PASS** | ForwardDiff d(S_priv)/d(q_maple) > 0 and d(T_soc)/d(q_maple) > 0 |


### Verification Receipt: `8b-is/ayeos-kernel` (`AyeFireThermalGovernor`)

- Status: **PASS** (4/4 checks passed)
- Verified UTC: `2026-11-28T18:00:00Z`

| Check | Category | Observed | Gate | Result | Detail |
|---|---|---|---|---|---|
| `ayefire_mtk_trajectory` | `completeness` | `0.0` | `== 0.0` | **PASS** | 201-point Tsit5 trajectory over coupled 2-state AyeFireThermalGovernor |
| `ayefire_T_die_q16_parity` | `q16_parity` | `0.123072` | `<= 0.25` | **PASS** | Coupled 2-state Q16.16 simultaneous Euler matches Tsit5 T_die within 0.25 K |
| `ayefire_u_fan_q16_parity` | `q16_parity` | `0.00861363` | `<= 0.02` | **PASS** | Coupled 2-state Q16.16 simultaneous Euler matches Tsit5 u_fan within 0.02 |
| `ayefire_thermal_cooling` | `stability` | `7.42103` | `> 0.0` | **PASS** | Die cools smoothly while fan governor ramps from 0.20 -> 0.583 |


<p align="center">
  <img src="aristotele_hybrid_graph.svg" alt="Aristotele Hybrid MoE Dyad Graph" width="860">
</p>
