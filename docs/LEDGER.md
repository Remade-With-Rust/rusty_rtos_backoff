# rusty_rtos_backoff — the ledger

Every number this package claims, with the run that produced it. A row
without a method is not a number. Counters before clocks; an external oracle
before a self-metric; the method line names the machine, the pinning, the arm
order and the null-arm floor for anything timed.

## Instruction counts on rv32imac (2026-12-25)

Method: `bench/rv32-ir/run.sh`. rv32imac, -O2, no LTO, one codegen unit, QEMU
`-icount shift=0`, retired instructions read from `minstret` around each row.
The count is exact: the same source gives the same number. Each row folds every
delay, every verdict and the final context into an anchor, and no anchor moved.
Counts include the loop around the call. No clock was used and no chip has run
this.

| row | what it drives | before (`c3e2292`) | after | change |
|---|---|---|---|---|
| `connect_common` | four client contexts, each until it is refused | 134816 | **118216** | -12.3% |
| `connect_edges` | eight edge contexts, each until it is refused | 206216 | **179016** | -13.2% |
| `climb_full` | base 1 to 65,535, context in memory | 142217 | **128617** | -9.6% |
| `forever_clamped` | `RETRY_FOREVER`, context in memory | 60840 | **56040** | -7.9% |
| `refused` | a context that is already spent | 40037 | 41637 | **+4.0%** |
| `driver_call` | one attempt behind a call | 65341 | **57441** | -12.1% |
| `ask_first` | `exhausted()` before every draw | 158216 | **135616** | -14.3% |

`refused` pays one instruction per call. A draw that is allowed saves 3.0 to
5.4 on average, depending on the row.

| commit | change | best row |
|---|---|---|
| `ca6d758` | test the count before the `RETRY_FOREVER` sentinel | `driver_call` -4.8% |
| `8cc0ec6` | the test that allows the draw also bounds the increment | `ask_first` -8.0% |
| `632b2ef` | double the jitter maximum by a shift below half the ceiling | `connect_edges` -4.7% |
| `c000cdf` | mark the refusal test as the unlikely arm, `#[inline]` | `connect_common` -3.4% |

At `opt-level = "s"`, the profile `firmware/README.md` asks for, still without
LTO: `connect_common` 205418 -> 119219, `connect_edges` 306018 -> 186419,
`climb_full` 156221 -> 108221, `forever_clamped` 67244 -> 46445, `refused`
46441 -> 36842, `driver_call` 66965 -> 55865, `ask_first` 212219 -> 121219. An
independent review measured `#[inline]` alone on the base: it is most of the gain
in the connect rows (`connect_common` 133819, `connect_edges` 204219), and all of
it in `refused`, which it takes to 35241. The other changes cost `refused` 4.5 %
here too.

**Refuted.** Rows in the order of the table. The commit bodies hold the
attempts made before the last change; these ran on the final code, whose rows
are 118216 179016 128617 56040 41637 57441 135616.

| attempt | rows |
|---|---|
| skip the jitter step when the maximum is already the ceiling | 131616 193616 131417 52852 41637 54296 147216 |
| the same order and mark in `exhausted()` | `ask_first` 144816, the others equal |
| a `NonZeroU32` divisor for the draw | equal in every row |

On the code just before the mark (122416 185016 132017 57640 41637 59021
139816): the draw after the jitter step, and `delay as u16` for the checked
conversion, are equal in every row; reading both 16-bit fields before the
refusal test costs `refused` 44837 and `driver_call` 59061.

The draw itself gave nothing: LLVM already drops the zero test, the saturating
add and the range check, and one `remu` is left.

**A trap in the rig.** On a drive with coarse file times, cargo took an edit
made right after a build for the old source and the rig printed the previous
counts for new code. `run.sh` now removes the fingerprints of the crates under
test before it builds. `bench/backoff-ir/run.sh` compares file times and can
miss the same case.

## Conformance (2026-09-16)

A count is a number and belongs here, with its method. This is the number the
README quotes, and it was missing from this file until the JSON package's
ledger was written and the omission showed up by comparison.

| quantity | value | method |
|---|---|---|
| calls agreeing with `backoff_algorithm.c` | **192 / 192** | `cargo test -p rusty_rtos_backoff-core`. 8 contexts x 24 calls. Our arm: `Backoff::next_backoff`. C arm: `oracle/backoff_driver.c` driving `backoff_algorithm.c` compiled verbatim from the pinned checkout (v1.4.2 at `14f4c88`), captured once into `oracle/backoff.trace`. Both arms are driven by the same LCG, written out identically, because `rand()` is implementation-defined and would make them incomparable by construction. |
| observables compared per call | **5** | status, delay, next jitter maximum, attempts done -- and the geometry line, which fails the run if the two arms are not executing the same table. |
| branches the workload must reach | **4** | jitter doubling, jitter clamping, attempts exhausted, `RETRY_FOREVER` never exhausting. A standing test fails if any is not reached. |
| poison rows | **2** | the inclusive jitter range (dropping the `+ 1`) and the integer-division doubling test (making the comparison exact); each fails the differential and a dedicated test. |

No clock number. The instruction counts are in the entry above.

## The build fact (2026-09-09)

| gate | result |
|---|---|
| `cargo check --workspace` on the host | passes at scaffold |
| `cargo check -p rusty_rtos_backoff-core --no-default-features` and `--features alloc` on `thumbv7em-none-eabihf`, `thumbv8m.main-none-eabihf`, `riscv32imac-unknown-none-elf`, `riscv32imafc-unknown-none-elf` | passes at scaffold (`kairos check`) |
| `cargo clippy --workspace --all-targets -- -D warnings` under the workspace lint policy | clean at scaffold |
| `cargo deny check` | see the hardening plan's H-08 row |

No speed number, no size number: nothing here has been measured. Nothing has
run on a chip.
