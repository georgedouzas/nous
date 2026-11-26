//! Nous→Python elaborator.
//!
//! Scope per openspec/changes/implement-compiler-mvp/specs/compiler/spec.md:
//! - elaborates `agent`, judged-mode `semantic type`, `semantic if`, `parallel for`,
//!   exhaustive `match`, `Answer[T]` unwrap to plain Python 3.11 importing from `nous.runtime`;
//! - assigns stable call-ids from (module path, structural path);
//! - emits .py + .pyi + source-map JSON per source;
//! - enforces the five-pattern reject-list.
//!
//! Not yet implemented.
