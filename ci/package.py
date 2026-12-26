"""Build fresh candidates and check the contents of both archives."""

from pathlib import Path
import tarfile

from cargo import CRATES, ROOT, Cargo


def files(root):
    paths = {Path("README.md")}
    for name in ("src", "examples", "benches", "tests"):
        paths.update(p.relative_to(root) for p in (root / name).rglob("*") if p.is_file())
    return paths


def unpack(archive, source, destination):
    name = archive.stem
    with tarfile.open(archive) as package:
        package.extractall(destination.parent, filter="data")
    (destination.parent / name).rename(destination)
    generated = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json"}
    paths = files(source)
    actual = {p.relative_to(destination) for p in destination.rglob("*") if p.is_file()}
    actual.difference_update(map(Path, generated))
    if actual != paths:
        raise ValueError(f"unexpected or missing files in {name}: {sorted(actual ^ paths)}")
    if (destination / "Cargo.toml.orig").read_bytes() != (source / "Cargo.toml").read_bytes():
        raise ValueError(f"stale manifest in {name}")
    for path in sorted(paths):
        if (destination / path).read_bytes() != (source / path).read_bytes():
            raise ValueError(f"stale {path} in {name}")


def build(directory, versions, offline):
    cargo = Cargo(directory / "pack", offline)
    cargo.run(ROOT, "package", "--workspace", "--allow-dirty")
    rules = directory / "rules"
    for name, source in CRATES.items():
        archive = cargo.target / "package" / f"{name}-{versions[name]}.crate"
        unpack(archive, source, rules / source.relative_to(ROOT))
    return rules
