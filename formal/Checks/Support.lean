module

public import Lean

/-!
Executable checks for `crates/cli/src/main.rs` (`main`, HZ-001 `one_flash`) and
`crates/cli/src/radio.rs` (`Observe::run`, `Reconstruct::run`, `Infer::run`).
Rational comparisons concern the emitted decimal values, not internal floating-point arithmetic.
-/

public section

namespace Checks

def run (cli : String) (args : Array String) (input : Option String := none) : IO String := do
  let out ← IO.Process.output { cmd := cli, args := args } input
  unless out.exitCode == 0 do
    throw <| IO.userError s!"{cli} {repr args} exited with {out.exitCode}:\n{out.stderr}"
  return out.stdout

def mustFail (cli : String) (args : Array String) (input : Option String := none) : IO Unit := do
  let out ← IO.Process.output { cmd := cli, args := args } input
  if out.exitCode == 0 then
    throw <| IO.userError s!"{cli} {repr args}: expected rejection, but the command succeeded"
  -- Only Rust main returning Err or clap rejecting arguments counts. Spawn errors propagate.
  let rejected := (out.exitCode == 1 && out.stderr.startsWith "Error: ") ||
    (out.exitCode == 2 && out.stderr.startsWith "error: ")
  unless rejected do
    throw <| IO.userError
      s!"{cli} {repr args}: unexpected failure (exit {out.exitCode}):\n{out.stderr}"

def parse (raw : String) : IO Lean.Json :=
  IO.ofExcept (Lean.Json.parse raw)

def field (j : Lean.Json) (key : String) : IO Lean.Json :=
  IO.ofExcept (j.getObjVal? key)

def rat (j : Lean.Json) : IO Rat := do
  let n ← IO.ofExcept j.getNum?
  return Rat.divInt n.mantissa ((10 : Int) ^ n.exponent)

def num (j : Lean.Json) (key : String) : IO Rat := do
  rat (← field j key)

def requireThat (ok : Bool) (message : String) : IO Unit := do
  unless ok do throw <| IO.userError message

def near (x y tol : Rat) (message : String) : IO Unit := do
  let err := if x < y then y - x else x - y
  unless err ≤ tol do
    throw <| IO.userError s!"{message}: got {x}, expected {y}; absolute error {err} exceeds {tol}"

end Checks
