# Engineering: pin a project toolchain

This example pins the compiler used by a project and records the language edition and minimum supported Rust version. Later project work uses the same outer shape.

Create a scratch directory outside this repository, then enter it.

Windows PowerShell:

```powershell
mkdir $env:TEMP\toolchain-pin
cd $env:TEMP\toolchain-pin
```

Linux and macOS:

```console
mkdir -p /tmp/toolchain-pin
cd /tmp/toolchain-pin
```

Create `rust-toolchain.toml`:

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
profile = "default"
```

Create `Cargo.toml`:

```toml
[package]
name = "toolchain-pin"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
```

From that directory, run:

```console
rustup show
rustc --version
```

Expected result:

- `rustup show` reports that the active toolchain comes from `rust-toolchain.toml`.
- `channel = "stable"` selects the compiler.
- `edition = "2024"` selects the language rules.
- `rust-version = "1.85"` declares the oldest supported compiler.

These three settings are independent. Changing the edition does not change the pinned compiler. Changing `rust-version` does not change the edition.

Remove the scratch directory when finished so it does not keep overriding the default toolchain.
