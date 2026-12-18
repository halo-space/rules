# Design

Each crate owns its error::Code. The error modules keep error context and
formatting, and delegate variant definitions to code. Keep rules::Fact and
move conversion to fact::Input with the existing into_facts method.

Use separate record modules for Update and Command. Decision describes the
result, runtime output collects it and Stats reports counts. Keep the invoke
action, updates, stats.hits and stats.commands. The new keys are required, with
no legacy mapping, duplicate fields or fallback defaults. Charge actual JSON
bytes including the new keys. Keep the facts projection and host boundary intact.

Ship the changes in the current unpublished candidate versions. Test the
standalone client against the two crates and the unpacked candidates.
