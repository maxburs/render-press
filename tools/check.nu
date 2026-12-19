# Runs the checks in CI's Test job, in order, stopping at the first failure.
#
#   nix develop -c nu tools/check.nu

const REPO = path self | path dirname | path dirname

def main [] {
  cd $REPO
  let steps = [
    [name run];
    [format {|| ^cargo fmt --check }]
    [lint {|| ^cargo clippy --all-targets -- -D warnings }]
    ["Rust tests" {|| ^cargo test }]
    ["Nushell tests" {|| ^cargo build; ^$nu.current-exe tests/nushell.nu }]
    [TypeScript {||
      ^pnpm --dir tools/term-harness install --frozen-lockfile
      ^pnpm --dir tools/term-harness check
    }]
  ]
  let start = date now
  for step in $steps {
    print $"(ansi cyan)== ($step.name)(ansi reset)"
    let began = date now
    try { do $step.run } catch {
      print $"(ansi red)== ($step.name) failed(ansi reset)"
      exit 1
    }
    print $"(ansi green)== ($step.name) passed in ((date now) - $began | format duration sec)(ansi reset)"
  }
  print $"(ansi green)== all passed in ((date now) - $start | format duration sec)(ansi reset)"
}
