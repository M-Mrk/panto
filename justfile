set unstable
set lists

set shell := ["bash", "-euo", "pipefail", "-c"]

default *args:
  @just --list

  @echo ""
  @echo "Assuming just run was meant!:"
  @just run {{args}}

# --
# ui
# --

ui_inputs := [
    "ui/package.json",
    "ui/pnpm-lock.yaml",
    "ui/tsconfig.json",
    "ui/vite.config.ts",
] ++ split(trim(`find ui/src ui/static -type f | sort`), "\n")

# builds the ui if changed
[script]
[cache(inputs=ui_inputs, outputs="ui/build/index.html")]
ui-build:
  pnpm --dir ./ui build 

# runs the ui on a dev server
ui-dev:
  pnpm --dir ./ui dev

ui-check:
  pnpm --dir ./ui check


# ----
# host
# ----
host_manifest := "./host/Cargo.toml"

host-check *args:
  cargo clippy --manifest-path {{host_manifest}} {{args}}

# compiles and runs host
host-run *args:
  cargo run --manifest-path {{host_manifest}} {{args}}

# compiles host
host-build *args:
  cargo build --manifest-path {{host_manifest}} {{args}}


# ----
# both
# ----

# check both ui and host
check *args:
  just ui-check
  just host-check {{args}}

# run host and compile ui if needed
run *args:
  just ui-build
  just host-run {{args}}

# build host and compile ui if needed
build *args:
  just ui-build
  just host-build {{args}}

clean:
  rm -r ./ui/build
  cargo clean --manifest-path {{host_manifest}}
