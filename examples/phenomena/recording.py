"""Record exactly which engine inputs produced a batch."""

from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def source_files():
    files = [
        *sorted((ROOT / "src").rglob("*.rs")),
        ROOT / "Cargo.toml",
        ROOT / "Cargo.lock",
        Path(__file__).with_name("main.rs"),
    ]
    return {str(f.relative_to(ROOT)): digest(f) for f in files}


def simulate(root):
    if root.exists() and any(root.glob("*/particles.csv")):
        raise FileExistsError(
            f"{root} already has samples. Select another --root to preserve the run."
        )
    root.mkdir(exist_ok=True, parents=True)
    env = os.environ.copy()
    if not shutil.which("cargo"):
        tools = Path.home() / ".rustup/toolchains/stable-x86_64-pc-windows-msvc/bin"
        env["PATH"] = str(tools) + os.pathsep + env["PATH"]
        env["RUSTC_WRAPPER"] = ""
    before = source_files()
    manifest = dict(version=1, source_sha256=before)
    if shutil.which("git"):
        manifest["head"] = subprocess.run(
            ["git", "rev-parse", "HEAD"], capture_output=True, text=True
        ).stdout.strip()
    with (root / "simulation.log").open("w") as out:
        subprocess.run(
            [
                shutil.which("cargo", path=env["PATH"]) or "cargo",
                "build",
                "--release",
                "--example",
                "phenomena",
            ],
            env=env,
            stdout=out,
            stderr=subprocess.STDOUT,
            check=True,
        )
        binary = (
            Path(env.get("CARGO_TARGET_DIR", "target"))
            / "release/examples"
            / ("phenomena.exe" if os.name == "nt" else "phenomena")
        )
        manifest["binary_sha256"] = digest(binary)
        manifest["source_changed_during_build"] = before != source_files()
        env["MATTERBABY_LAB_DIR"] = str(root)
        status = subprocess.run(
            [str(binary.resolve())], env=env, stdout=out, stderr=subprocess.STDOUT
        )
    manifest["exit_code"] = status.returncode
    manifest["input_sha256"] = input_files(root)
    (root / "manifest.json").write_text(json.dumps(manifest, indent=2))
    if status.returncode not in (0, 1):
        status.check_returncode()
    if status.returncode:
        print("Solver checks failed. Rendering recorded failures.", flush=True)


def input_files(root):
    return {
        f.as_posix(): digest(root / f)
        for f in sorted(
            p.relative_to(root)
            for name in ("particles.csv", "series.csv", "initial.bin", "schema.json")
            for p in root.glob("*/" + name)
        )
    }


def verify(root, case):
    schema = case / "schema.json"
    if schema.exists() and json.loads(schema.read_text())["version"] != 1:
        raise ValueError("Unsupported lab schema. Check the exporter before rendering.")
    manifest = root / "manifest.json"
    if manifest.exists():
        fingerprints = json.loads(manifest.read_text())["input_sha256"]
        for name in ("particles.csv", "series.csv"):
            p = case / name
            if digest(p) != fingerprints[p.relative_to(root).as_posix()]:
                raise ValueError(f"Input changed since recording: {p}")
