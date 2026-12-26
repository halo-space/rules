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


def run(cargo, directory, rules=None, versions=None):
    source = "From source" if rules else "From crates.io"
    example = "Run" if rules else "Run from crates.io"
    resolved = {}
    for name, path in (("rules", "."), ("flows", "flows")):
        client = directory / f"{name}-client"
        text = ((rules or ROOT) / path / "README.md").read_text()
        deps = block(text, source, "toml")
        code = block(text, example, "rust")
        (client / "src").mkdir(parents=True)
        (client / "src/main.rs").write_text(code + "\n")
        manifest = f"""[workspace]

[package]
name = "{client.name}"
version = "0.0.0"
edition = "2024"
publish = false

{deps}
"""
        if rules and name == "flows":
            manifest += PATCH
        (client / "Cargo.toml").write_text(manifest)
        if rules:
            expected = versions if name == "flows" else {"halo-rules": versions["halo-rules"]}
        else:
            pin = tomllib.loads(deps)["dependencies"][name]["version"]
            if not pin.startswith("="):
                raise ValueError(f"expected an exact {name} README version")
            expected = {"halo-rules": None, f"halo-{name}": pin[1:]}
        resolved[name] = cargo.client(client, expected, rules)
    return resolved
