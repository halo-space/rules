"""Select the workspace minimum and compare the consumer's compiler release."""

import re


def version(value):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", value):
        raise ValueError(f"expected three Rust version components, got {value}")
    return tuple(map(int, value.split(".")))


def minimum(declared):
    return max(declared, key=version)


def compare(cargo, client, declared, require_minimum):
    # Cargo can use a different compiler than the rustc on the shell's PATH.
    output = cargo.run(client, "rustc", "--quiet", "--locked", "--bin", "consumer", "--", "--version")
    match = re.fullmatch(
        r"rustc ([0-9]+\.[0-9]+\.[0-9]+(?:-[\w.-]+)?)(?: \([^()\n]+\))?", output.strip()
    )
    if not match:
        raise ValueError(f"unrecognized rustc release: {output.strip()!r}")
    running = match[1]
    required = minimum(declared)
    actual = version(running.partition("-")[0])
    floor = version(required)
    if actual < floor:
        raise ValueError(f"rustc {running} is below required {required}")
    if running != required and (require_minimum or actual == floor):
        raise ValueError(f"expected exact rustc {required}, got {running}")
    return {
        "declared": declared,
        "minimum": required,
        "running": running,
        "comparison": "equal" if running == required else "above",
    }
