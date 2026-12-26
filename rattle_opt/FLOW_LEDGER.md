# Stiffness checks

Target main, Apache-2.0, no separate license found in either solver. No issue prerequisite, PR template or AI restriction found. The open changes to the tableau and final output do not duplicate this work. Leave the workflow unchanged.

Both solvers form two copies of each difference solely to take a dot product. Name each difference once and drop it before computing the next. The default check period is 1,000 accepted steps. A shorter solve may not benefit. At 1,024 binary64 coordinates and 100 checks this saved 200 allocations per integration. The Rattle model uses scalar binary64 with one fixed reduction order. It does not cover nalgebra internals, Rust allocation or the integrator.
