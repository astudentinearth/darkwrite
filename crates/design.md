
# Rust core design document
This file contains design decisions/conventions for developing with Rust.

---

# Crate overview

## `darkwrite_core`
Where all the business logic, filesystem and database interactions live. It doesn't know Node even exists. We design like Node isn't part of the equation. The only exception is plain data structures like FontStyle. Sprinkling some macros on those are allowed until we find a better design

## `darkwrite_napi`
Contains all the toxic N-API glue code, away from our pure core.

# Naming conventions
Data structures/types that will be exposed to Node.js (or the browser) must be prefixed with `N`, such as `NWorkspace`.
Delegated member functions don't need their name changed.

# Consumption over Node.js
Just import the addon and move on.

# Consumption in renderer
By default, renderer should only consume type declarations. For utilities that are worth sharing, we can consider a separate WASM configuration.

# Consumption in Tauri
Once Tauri v3 introduces CEF support, we might be able to escape Node hell. In case of Tauri, the app will directly consume the core crate, however we might need to help with type conversions a bit.
