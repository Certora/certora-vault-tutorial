# Toolchain notes for resuming this run

Pins: AutoProver `a198b6277a7d1175b645af60221d38f15c7b2242` (`certora-cvlr`, through `uvx`),
`certora-prover-cli==0.2.6`. The two wrappers live in `.certora_internal/cvlr/`, which is git
ignored, so a fresh checkout writes them again (the Solana flow's Phase 0 has the text).

What `certora-cvlr toolchain` needed on a fresh cloud container, and what worked:

```bash
rustup toolchain install 1.90.0 --profile minimal
cargo +1.90.0 install --locked --force cargo-certora-sbf --version 0.3.5
cargo +1.90.0 install --locked rustfilt --version 0.2.1
```

The fourth command it prints, `cargo certora-sbf --no-build --no-rustup --platform-tools-root
/root/.cache/solana --tools-version v1.53`, failed behind the session's HTTPS proxy
("Failed to GET https://github.com/Certora/certora-solana-platform-tools/releases/latest": its
HTTP client does not trust the proxy's CA). Fetching the same release archive with `curl` and
unpacking it where the tool looks made `toolchain` report `ok`:

```bash
T=/root/.cache/solana/v1.53/platform-tools-certora
mkdir -p "$T" && cd "$T"
curl -fsSL -o pt.tar.bz2 https://github.com/Certora/certora-solana-platform-tools/releases/download/v1.53-certora/platform-tools-linux-x86_64.tar.bz2
tar -xjf pt.tar.bz2 && rm pt.tar.bz2
```

Run the `cargo install` commands from outside the repository: its `rust-toolchain.toml` pins
1.79.

To prove, the session needs `CERTORAKEY` in its environment and `prover.certora.com` on its
network allowlist.
