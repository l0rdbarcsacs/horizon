import Checks.Physics
import Checks.Radio

/-! Run the physics and interferometry checks against the same `horizon-cli` executable. -/

def main (args : List String) : IO Unit := do
  let [cli] := args | throw <| IO.userError "usage: lean --run Verify.lean <path-to-horizon-cli>"
  Checks.Physics.check cli
  Checks.Radio.check cli
