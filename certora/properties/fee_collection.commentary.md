# fee_collection

process_collect_fee is not in the program: its file is not declared in processor/mod.rs. The rules drive the account loader and the state transition, which are. None of the four rules reaches the token model, the PDA stand-in or the 256-bit arithmetic named below.

Stand-ins on the path: the token model and arbitrary PDA derivation in `specs/invariants/model.rs`, and 256-bit arithmetic in `utils/math.rs`. Token delegates are not modelled. Under the `certora` feature the program's `require!` macros end the path instead of returning Err, so rejections are stated as facts that hold after success. The functions reported as external are destructors (`Rc::drop_slow`, `drop_in_place`).

