# Rust for the services, Python for the training worker

The requirements document names no language. The services are in Rust, the training worker is in Python and the web pages are in TypeScript. The alternative was Python for all but the web pages: one language fewer, but slower at run time. The cost of this choice is a third language and more work to connect each hardware vendor's runtime.
