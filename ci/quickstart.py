"""Compile the documented clients in independent projects."""

import tomllib

from cargo import PATCH, ROOT


def block(readme, heading, language):
    section = readme.partition(f"### {heading}\n")[2].partition("\n##")[0]
    body = section.partition(f"```{language}\n")[2]
    code, end, _ = body.partition("\n```")
    if not code or not end:
        raise ValueError(f"missing {language} block under README heading '{heading}'")
    return code


def pin(deps, name, versions):
    package = f"halo-{name}"
    version = f"={versions[package]}"
    manifest = tomllib.loads(deps)
    entry = manifest.get("dependencies", {})
    dep = entry.get(name) if isinstance(entry, dict) else None
    if (
        set(manifest) != {"dependencies"}
        or not isinstance(dep, dict)
        or dep.get("package") != package
        or dep.get("version") != version
        or dep.keys() - {"package", "version", "features", "default-features"}
    ):
        raise ValueError(f"expected README dependency {name} on crates.io {package} {version}")


def client(directory, deps, code):
    (directory / "src").mkdir(parents=True)
    (directory / "src/main.rs").write_text(code + "\n")
    (directory / "Cargo.toml").write_text(f"""[workspace]

[package]
name = "{directory.name}"
version = "0.0.0"
edition = "2024"
publish = false

{deps}
""")
    return directory


def run(cargo, directory, versions, rules=None):
    resolved = {}
    for name, path in (("rules", "."), ("flows", "flows")):
        text = ((rules or ROOT) / path / "README.md").read_text()
        expected = versions if name == "flows" else {"halo-rules": versions["halo-rules"]}
        deps = block(text, "From crates.io", "toml")
        pin(deps, name, versions)
        code = block(text, "Run from crates.io", "rust")
        if rules is not None:
            source = block(text, "From source", "toml")
            if name == "flows":
                source += PATCH
            local = client(directory / f"{name}-source", source, block(text, "Run", "rust"))
            cargo.client(local, expected, rules)

            deps += PATCH
            if name == "flows":
                deps += 'halo-flows = { path = "../rules/flows" }\n'
        app = client(directory / f"{name}-client", deps, code)
        resolved[name] = cargo.client(app, expected, rules)
    return resolved
