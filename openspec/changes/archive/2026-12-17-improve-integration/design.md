# Design

Registry::bind adapts a reusable callback with declared routes to the existing Factory and Component contracts. A callback borrows flow::Context and returns a Send BoxFuture, so it can use controls across await points. Only absent, null or empty object configuration is allowed. Use Registry::register for configuration and per-node initialization. Share name validation, route compilation, controls and diagnostics.

The document host builds a strict chain for a selected prefix and registers only the selected operations. The last node completes normally. Keep document identity and correlation fields in the caller message and stage output in the payload. No document services enter the runtime.

The halo-flows package exports flows and depends on halo-rules 0.3 for JSON parsing. Publish rules before flows. CI runs the documented registry version in a temporary workspace and separately exercises both packaged READMEs against the real candidate archives. Retain the checkout consumer for local API coverage.
