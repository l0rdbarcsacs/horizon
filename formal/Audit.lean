import Lean

/-!
Collect public theorem roots for `leanexport Horizon -- …`. Check all local declarations,
including private helpers, before emitting any names. The export checker audits dependencies.
-/

open Lean

private def sourceModules : IO (Std.HashSet Name) := do
  let mut modules : Std.HashSet Name := {}
  for path in (← (System.FilePath.mk "Horizon").walkDir) do
    if path.extension == some "lean" then
      modules := modules.insert (← moduleNameOfFileName path none)
  return modules

private def checkDeclaration (mod : Name) (info : ConstantInfo) : IO Unit := do
  if info.isAxiom then
    throw <| IO.userError s!"{mod}: custom axiom {info.name}"
  if info.isUnsafe || info.isPartial then
    throw <| IO.userError s!"{mod}: unsafe or partial declaration {info.name}"
  if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
    throw <| IO.userError s!"{mod}: incomplete declaration {info.name}"

def main : IO Unit := do
  initSearchPath (← findSysroot)
  -- Load the full environment: exported signatures alone can hide theorem bodies.
  let env ← importModules #[{module := `Horizon}] {}
  let mut pending ← sourceModules
  let moduleCount := pending.size
  let mut roots : Array Name := #[]
  for mod in env.header.moduleNames, data in env.header.moduleData do
    unless mod.getRoot == `Horizon do continue
    if mod != `Horizon then
      unless pending.contains mod do
        throw <| IO.userError s!"{mod}: imported without a corresponding source file"
      pending := pending.erase mod
    let before := roots.size
    for info in data.constants do
      checkDeclaration mod info
      let n := info.name
      -- Private names are internal. Lean can also realize equations of imported definitions here.
      if n.isInternalDetail || n.anyS Meta.isEqnLikeSuffix then continue
      unless mod.isPrefixOf n.getPrefix ||
          (mod == `Horizon.Array && (`Horizon.Baselines).isPrefixOf n.getPrefix) do
        throw <| IO.userError s!"{mod}: misplaced declaration {n}"
      if let .thmInfo _ := info then
        roots := roots.push n
    if mod != `Horizon && roots.size == before then
      throw <| IO.userError s!"{mod}: no public theorems"
  for missing in pending do
    throw <| IO.userError s!"{missing}: source module not imported by Horizon"
  if roots.isEmpty then
    throw <| IO.userError "Horizon has no public theorems"
  IO.eprintln s!"Horizon: {roots.size} public theorems across {moduleCount} model modules"
  for n in roots.qsort Name.lt do
    IO.println n
