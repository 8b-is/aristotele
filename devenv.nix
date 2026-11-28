{ pkgs, lib, ... }:

{
  name = "aristotele";

  # Reproducible Rust + Node.js toolchain across macOS, Linux, and CI
  languages.rust = {
    enable = true;
    channel = "stable";
    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
    ];
  };

  languages.javascript = {
    enable = true;
    package = pkgs.nodejs_22;
  };

  packages =
    with pkgs;
    [
      sccache
      cmake
      protobuf
      pkg-config
      jdk21
      git
      curl
      jq
      openssl
    ]
    ++ lib.optionals stdenv.isLinux [
      wild
    ];

  env = {
    RUSTC_WRAPPER = "${pkgs.sccache}/bin/sccache";
    JAVA_HOME = "${pkgs.jdk21}";
    ARISTOTELE_ENV = "development";
  };

  scripts = {
    aristotele-setup.exec = ''
      cargo run --bin aristotele -- dev-setup "$@"
    '';

    aristotele-verify.exec = ''
      cargo clippy --workspace --all-targets -- -D warnings -F unsafe_code
      cargo test --workspace
      (cd firebase-app && npm run check)
      (cd adk-agent-loop && cargo test && cargo run -- --check --env dev)
    '';

    aristotele-emulators.exec = ''
      cd firebase-app
      npm run dev:emulators
    '';

    aristotele-adk-check.exec = ''
      cargo run --manifest-path adk-agent-loop/Cargo.toml -- --check --env dev
    '';
  };

  enterShell = ''
    echo "Aristotele devenv ready:"
    echo "  rustc:  $(rustc --version)"
    echo "  node:   $(node --version)"
    echo "  java:   $(java -version 2>&1 | head -n 1)"
    echo "  next:   aristotele-setup --dry-run | aristotele-verify | aristotele-emulators"
  '';
}
