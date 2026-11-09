#!/usr/bin/env python3
"""Compile all pinned grammars with the WASI SDK using Zed's compiler flags."""
import argparse
import os
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--grammar-dir", type=Path, help="Existing pinned grammar checkout")
    parser.add_argument("--sdk", type=Path, help="WASI SDK root (defaults to WASI_SDK_PATH)")
    parser.add_argument("--output-dir", type=Path, help="Keep WASM files here (e.g. grammars for Zed's cache)")
    args = parser.parse_args()
    sdk = args.sdk or (Path(os.environ["WASI_SDK_PATH"]) if os.environ.get("WASI_SDK_PATH") else None)
    if sdk is None:
        parser.error("set WASI_SDK_PATH or pass --sdk with Zed's downloaded SDK directory")
    clang = sdk.resolve() / "bin" / "clang"
    subprocess.run([str(clang), "--version"], check=True)
    manifest = tomllib.loads((ROOT / "extension.toml").read_text())
    if args.output_dir:
        args.output_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="notist-wasm-") as temporary:
        temporary = Path(temporary)
        source = args.grammar_dir.resolve() if args.grammar_dir else temporary / "grammar"
        if not args.grammar_dir:
            grammar = manifest["grammars"]["notist"]
            subprocess.run(["git", "clone", "--quiet", grammar["repository"], str(source)], check=True)
            subprocess.run(["git", "-C", str(source), "checkout", "--quiet", grammar["rev"]], check=True)
        head = subprocess.check_output(["git", "-C", str(source), "rev-parse", "HEAD"], text=True).strip()
        for name, grammar in manifest["grammars"].items():
            if head != grammar["rev"]:
                raise SystemExit(f"{name}: expected {grammar['rev']}, got {head}")
            src = source / grammar.get("path", ".") / "src"
            output = (args.output_dir.resolve() if args.output_dir else temporary) / f"{name}.wasm"
            command = [str(clang), "-fPIC", "-shared", "-Os",
                       f"-Wl,--export=tree_sitter_{name}", "-Wl,--max-memory=4294967296",
                       "-o", str(output), "-I", str(src), str(src / "parser.c")]
            if (src / "scanner.c").exists():
                command.append(str(src / "scanner.c"))
            subprocess.run(command, check=True)
            if output.read_bytes()[:8] != b"\x00asm\x01\x00\x00\x00":
                raise SystemExit(f"{name}: invalid WebAssembly module header")
            print(f"{name}: WASM compilation passed", flush=True)


if __name__ == "__main__":
    main()
