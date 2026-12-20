# Runs the checks in CI's Test job, in order, stopping at the first failure.
#
#   nix develop -c nu tools/check.nu

const REPO = path self | path dirname | path dirname

def main [] {
  cd $REPO
  let steps = [
    [name run];
    [format {|| ^cargo fmt --check }]
    [spelling {|| ^typos }]
    [lint {|| ^cargo clippy --all-targets -- -D warnings }]
    ["kit bounds" {|| kit-bounds }]
    ["Rust tests" {|| ^cargo test }]
    ["Nushell tests" {|| ^cargo build; ^$nu.current-exe tests/nushell.nu }]
    [TypeScript {||
      ^pnpm install --frozen-lockfile
      ^pnpm check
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

# src/kit holds code that knows nothing of charts, so it may use other crates
# and itself, but nothing else in render-press.
def kit-bounds [] {
  let found = glob src/kit/**/*.rs | each {|file|
    open $file | lines | enumerate
    | where item =~ 'crate::(?!kit\b)'
    | each {|line| $"($file | path relative-to $REPO):($line.index + 1): ($line.item | str trim)" }
  } | flatten
  if ($found | is-not-empty) {
    print "src/kit uses render-press code outside src/kit:"
    $found | each { print $"  ($in)" }
    error make { msg: "src/kit reaches outside src/kit" }
  }
}
