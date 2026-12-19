# Rattle Todo

A small terminal app for trying out [Anthropic's Rattle](https://github.com/anthropics/rattle). Add tasks, list them, and mark them complete. Tasks are kept in memory and disappear when you quit.

## Try it on your Mac

With `rustc` installed, run this from the `rattle-todo` folder:

```sh
bash run-preview.sh
```

Then enter a command per line:

```text
add Buy milk
add Read the Rattle guide
done 1
list
quit
```

`list` shows `1. [x] Buy milk` and `2. [ ] Read the Rattle guide`. Try `done 1` twice to see how the app handles a task that's already complete.

**The preview is not a Rattle build.** It temporarily strips the proof annotations from `src/rules.rt` and compiles the same runtime code with Rust. Use it to try the UI without bootstrapping the Rattle compiler.

## What Rattle adds

1. [`src/main.rs`](src/main.rs) reads commands and calls `complete` on the selected task's `done` flag.
2. [`src/rules.rt`](src/rules.rt) sets the flag to `true` and returns whether it changed. `done.old` is the input state, `done.new` is the state after the mutable borrow ends, and `result` is the return value. The contracts say the flag ends up `true` and the function reports a change exactly when it was previously `false`.
3. [`proofs/Lib.antt`](proofs/Lib.antt) configures Rattle's standard proof tactic. Rattle turns the contracts into proof obligations about its intermediate representation. AnTT checks proofs of those obligations. Unlike a test, a successful proof covers *every* input covered by the contract, under Rattle's model and assumptions. This particular contract is about the flag, not about command parsing or what appears on screen.

`#[total]` also asks the checker to establish termination and no panics, subject to the language's documented assumptions. The CLI itself has no custom functional contract.

## Build and check with Rattle

Rattle is an unaudited research preview. Its published toolchain requires **x86-64 Linux with AVX2**. Follow the [upstream build instructions](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) first; bootstrapping is documented to take 4–6 hours and require 32 GiB of RAM.

From the `rattle/` Bazel workspace **inside** your Anthropic Rattle checkout, copy this demo in and build it with proofs enabled:

```sh
mkdir -p examples/todo_demo
cp -R /path/to/rattle-todo/BUILD.bazel /path/to/rattle-todo/src /path/to/rattle-todo/proofs examples/todo_demo/
bazel build //examples/todo_demo:todo
bazel run //examples/todo_demo:todo
```

Once the build passes, try changing `let changed = !*done;` to `let changed = false;` in the workspace copy. Ordinary Rust still accepts the code, but the Rattle build should reject it: on an incomplete task the function must return `true`. Restore the original line afterward.

**Verification status:** the native Rust preview was smoke-tested; the Rattle compiler and proof checker were not run on this Apple Silicon Mac.
