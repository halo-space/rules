# Design

Each stage scans unique handles in input or bucket order for each prefix.
One prefix cannot reuse an Alpha result. With more prefixes, the furthest
Alpha reached for a handle determines every earlier Alpha result. They passed,
otherwise the scan would have stopped. Store the position and outcome of that
last evaluation. A false outcome can only stop the scan at its own position.

Keep the state local to a single stage. Touch it only on reaching an Alpha.
Evaluate each intervening Join for the current prefix, even if a later Alpha
failed on another prefix. A new Alpha may be reached after an earlier Join
stopped a previous prefix. Propagate errors immediately and never cache them.

Use a sparse representation to avoid reserving the full input when only a
small bucket or one witness is visited. Measure peak live requested bytes
relative to the prepared inputs. Measure wall time separately, without the
allocation meter. Compare the same release fixtures before and after.
