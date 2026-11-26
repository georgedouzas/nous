//! Determinism linter.
//!
//! v1 reject-list (literal AST patterns) per openspec/changes/implement-python-compat-hooks:
//! exec, eval, dynamic compile/__import__ with non-literal arg, threading/multiprocessing,
//! sys.modules or nous.runtime hook reassignment, ctypes without wrapping,
//! subprocess not routed through a declared tool.
//!
//! Not yet implemented.
