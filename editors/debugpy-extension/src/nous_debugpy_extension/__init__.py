"""debugpy adapter extension for Nous.

Scope per openspec/changes/implement-tooling-overlays/specs/tooling/spec.md:
- speak DAP so any DAP client inherits the capability
- step-over at a semantic call site pauses immediately after return
- expose verdict, provenance, confidence, cost on the stopped frame
- load a run log and expose each entry by call_id via the compiler's source map

Not yet implemented.
"""

__version__ = "0.1.0"
