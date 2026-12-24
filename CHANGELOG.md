# Changelog

All notable changes to Aero are documented in this file.

## [1.2.7] - unreleased

Most of this release is the core packages finally doing what their headers said, a few syntax papercuts, and a toolchain that behaves the same on Linux, Windows and macOS. The whole workspace suite now runs on Linux and Windows, the interop cases run on all three, and the twelve packages under `core/` are all exercised by `cargo test`.

### Fixed — Linux CRT symbols

- **`hello.aero` segfaulted and AOT links failed on Linux**: codegen only builds one module, so `snprintf` and the environment setter were emitted as the Windows CRT names `_snprintf` and `_putenv_s`. glibc has neither. MCJIT bound the relocation to zero and crashed; AOT died on the undefined symbols. The ELF `--defsym` alias added earlier never really worked — `ld` evaluates the expression before libc is loaded.
- The names are fixed up per target right before the object is written and before the JIT engine is created: `_snprintf` becomes `snprintf`; `_putenv_s` becomes `aero_putenv_s`, a small setenv/unsetenv shim that still deletes the variable when the value is empty. Windows keeps calling the CRT, and freestanding targets are left alone. On Linux the suite went from 256 passing / 160 failing to 414 / 3; the three left only make sense on Windows.

### Fixed — Vec element stride

- **`aero_size` added field sizes up without alignment padding**, so `struct { bool, i32 }` measured 5 bytes. `Vec` used that number as its element stride and `malloc`/`memcpy` length, so pushing a second element wrote past the allocation and corrupted the heap.
- It now computes the real ABI layout: each field starts at its own alignment, the struct is padded to its strictest field alignment, and enums get their tail padding. Vec strides, field offsets, arrays and nested structs stay consistent.
- Regression tests compare `aero_size` against LLVM's `DataLayout` for bool, i32, mixed and nested structs, plus tuples, arrays and enums. A JIT smoke test pushes two `Mixed { bool, i32 }` values through the grow path.

### Syntax

- **Parentheses around conditions are optional**: `if x > 0`, `while i < n` and `for x in items` parse without them, and the old `if (x > 0)` form is untouched. A bare condition stops at the block brace, so a struct literal in a condition still needs its own parentheses.
- **`elif` is an alias for `else if`**: `elif cond { ... }` chains and mixes with the long form. `elif` is still an identifier to the lexer, so the parser only accepts it right after an `if` block; anywhere else it reports that it must follow an `if`. Conditions after `elif` take either spelling.
- Tests cover both spellings, nested conditions, and the brace-versus-struct-literal case.

### Editor and diagnostics

- **LSP columns and offsets are UTF-16**: the protocol counts UTF-16 code units, so the compiler's byte columns are converted at the edge and Chinese lines land where the editor expects.
- **The terminal caret lines up with Chinese text**: the diagnostic renderer counts characters instead of bytes, so the caret sits under the right glyph.
- **Clippy reports columns in bytes**, consistent with the lexer and `AeroError`, and the caret is converted to a character column when it is rendered. Counting characters inside the lint made the caret drift left on lines with Chinese.

### Core packages

- **aero-json parses for real**: `parse_json` used to ignore its input and return a null node, so every lookup read `0` or an empty string. It is now a recursive-descent parser for null, booleans, integers, floats, string escapes, arrays and objects, with keys kept in source order. 1.2.x cannot declare a struct field of its own type, so there is no recursive `JsonValue`. The document is a flat node table instead: `JsonDoc` owns the nodes and they are chained with `first_child` / `next_sibling`. Every node field is 8 bytes, so the table stays a flat `Vec` of fixed-size records. Accessors take `&JsonDoc` plus a node index, and an out-of-range index comes back as `JSON_INVALID` instead of touching memory. `json_get_int` / `json_get_str` keep their signatures but parse first and only look at top-level members.
- **aero-http returns the response body**: `http_get` / `http_post` never captured anything, because libcurl's default write callback sent the body to stdout and `HttpResponse.data` was always empty. A `tmpfile()` handle now goes in as `CURLOPT_WRITEDATA`, and the body is read back after `perform`. The accessors take `&HttpResponse` — passing the struct by value moved it, which is why the documented example never compiled. `http_error` is new. `ok` still means "the transfer ran", not "2xx"; a 404 body is captured like any other response.
- **aero-csv respects quoting**: `csv_count_fields` only counted commas, so `"a,b"` came back as two fields and a newline inside quotes cut the record in half. `parse_csv` now runs a small state machine over the whole document and returns a `CsvDoc`: quoted fields, `""` as a literal quote, newlines kept inside quotes, `\r\n` accepted. Records are stored flat and `row_start[r]` points at the first field of row `r`. Bad indices return `""` / `0` instead of reading past the table. A blank line is skipped rather than becoming a one-field row. An unterminated quote sets `ok=false` but keeps the rows parsed before it. `csv_record` is new. The old helpers keep their signatures and now go through the parser.
- **aero-toml reads sections and typed values**: `toml_parse_line` only found an `=` and took the rest of the line as a string. So `[server]` was recognized but never applied, `port = 8080` came back as the text `"8080"`, and an escape stayed a backslash and a letter. `parse_toml` walks the document and returns a `TomlDoc` of flat `(section, key, value, kind)` entries, with `kind` being `TOML_STRING` / `TOML_INT` / `TOML_FLOAT` / `TOML_BOOL` / `TOML_ARRAY`. Basic strings handle `\" \\ \n \t \r \b \f \uXXXX`, literal strings stay raw, numbers drop their underscores, and arrays keep the text between the brackets. `[a.b]` keeps its dotted name and `[[items]]` is a repeated section. Comments are stripped only outside quotes, so `b = "x#y"` still works. Multi-line strings, arrays spanning lines and inline tables are still out of scope and documented as such.
- **aero-regex links again and returns groups**: the package asked for `[link] libs = ["regex"]`, but there is no `libregex` on a Linux box — `regcomp` lives in libc. Every consumer died at the linker with `cannot find -lregex`. The link flag is gone. `REG_ICASE` was defined as `4`, which is actually `REG_NEWLINE`, so compiling case-insensitively silently turned on newline mode. The constants now match `regex.h`. `regexec` was called with `nmatch=1`, so only the whole match came back. `regex_find_groups` asks for ten slots and keeps starts and ends in a `Vec<i64>`, with `-1` for a group that did not participate. `\d` `\w` `\s` are rewritten to the POSIX classes before `regcomp`, including inside a bracket expression.
- The JSON, HTTP, CSV, TOML and regex packages now each have a `tests/` package that exercises the real API, and `cargo test` builds and runs them through the `aero` binary. They go through AOT rather than the JIT because that is the path that has to link libcurl. The HTTP test starts `tests/server.py` on a random port and passes it in `AERO_HTTP_TEST_PORT`; with no Python on `PATH` it says so and skips that one test instead of failing for the wrong reason.
- `docs/api/language-api.md` documents the JSON node table, `JSON_INVALID`, the `as_*` accessors, the new `&HttpResponse` signatures, and how to run each package's tests. The `http-api-service.md` example now compiles; it used to call `http_ok` and `http_body` on the same value.
- **aero-net talks to sockets on both platforms**: the package called Winsock directly, so on anything that is not Windows every symbol was undefined at link time. It now keeps one implementation per platform: `src/lib.aero` uses the POSIX calls (`socket`, `connect`, `send`, `recv`, `close`), and `src/lib.windows.aero` keeps the Winsock one. The language has no conditional compilation, so the split is done where the file is already chosen: `aero-pm` reads `src/lib.<os>.aero` when it exists and falls back to `src/lib.aero`, and the manifest grew `[link.windows]` / `[link.unix]` groups so `libs = ["ws2_32"]` is only linked on Windows. A plain `[link]` section keeps its old meaning. `net_init` / `net_cleanup` still exist and are empty on POSIX. The loopback test package starts `tests/server.py` on a random port, connects, sends, reads the reply back and compares it.
- **aero-regex has no Windows build yet**: `regcomp` / `regexec` come from POSIX `regex.h`, and the MinGW CRT does not ship it, so there is no Windows path to link against. Its test package now prints `SKIP aero-regex: no POSIX regex.h on Windows` and returns, instead of failing for a reason that has nothing to do with the change under test, and `docs/api/language-api.md` says so at the top of the regex section. A bundled engine or a hand-rolled matcher is 1.2.8 work.
- **The six remaining core packages have test programs**: aero-collections, aero-crypto, aero-io, aero-logger, aero-time and aero-test each get a `tests/` package that `cargo test` builds and runs through the `aero` binary — stack and ring buffer behaviour, the NIST SHA-256 vectors plus the error paths, a checked-in file fixture next to a missing-file case, logger prefixes and indentation line by line, time formatting boundaries and negative inputs, and the aero-test helpers themselves. `assert_true` no longer accepts `bool == false`; `!cond` is the spelling that type-checks. With the five from the section above and aero-net, all twelve packages under `core/` are now exercised by `cargo test`.

### Interop and CI

- **The bindings build real artifacts in the test suite**: the CLI integration tests now compile and load a shared library from a C caller, a C++ caller from the C++ binding, a Python extension through a CPython import, and the instrumented executable for `aero cov`. A missing compiler skips with a reason, and `AERO_REQUIRE_INTEROP` turns a skip into a failure in CI.
- **`aero cov` counts each statement once**: the denominator counted counter slots while the numerator counted unique lines, so three statements on one line reported `1/3`. Both sides are now counted per statement, and the display is aggregated by line.
- **The whole test suite runs on Linux**: a new Linux job installs LLVM 22 and the interop toolchain, then runs `cargo test --workspace` with `AERO_REQUIRE_INTEROP=1`, so a missing compiler cannot hide a skipped case. `libcurl4-openssl-dev` is installed for the HTTP package tests. Release, Android and iOS keep their current behaviour.
- Windows-only checks — the abort diagnostic, kernel32 linking, `C:/Windows` — stay gated to Windows, so Linux stays green without dropping that coverage.
- **The interop cases run on three platforms**: the single Linux job became a linux-x64 / windows-x64 / macos-arm64 matrix. Every leg runs the cases where the artifact is consumed by another language — aot exe, `--shared` from a C caller, `--cpp` from a C++ caller, `--pyext` through a CPython import, and the instrumented binary for `aero cov` — then audits which of them really ran. The full workspace suite runs on Linux and on Windows, so the matrix replaced the separate Ubuntu job instead of building LLVM twice.
- **The Windows leg runs the whole workspace suite**: it installs LLVM 22 and the MinGW UCRT64 toolchain, `libsqlite3` and `libcurl` for the core package tests, and runs `cargo test --workspace` with `AERO_REQUIRE_INTEROP=1` — the same bar as Linux. The leg had been a blind spot, and it immediately showed two things: aero-net linked Winsock symbols regardless of target, and aero-regex needs POSIX `regex.h`. The first is fixed above, the second is an explicit skip that prints its reason.
- **`aero build --shared` writes a real install name on macOS**: the dylib was created without `-install_name`, so dyld recorded the path of the temporary output directory. A caller that linked the library from anywhere else died at startup with `Library not loaded`. Darwin builds now pass `-Wl,-install_name,@rpath/<name>.dylib`, the name comes from the output file stem, and a unit test checks the flag; other targets are unchanged.
- **The C++ binding links on macOS**: exports whose name is a C++ keyword are aliased in the generated header, `double double_(double x) asm("double")` style. Mach-O prefixes every C symbol with `_`, so the caller asked for `double` while the dylib exported `_double`, and the build died with `Undefined symbols for architecture arm64`. The header generator now prefixes the label on Darwin, picked from the target triple rather than the host, so `--cpp --target aarch64-apple-ios` gets it right from a Mac as well. The interop fixture stopped needing the alias at all and exports `twice` instead of `double`. The target-triple cases are covered by unit tests, and the macOS leg builds and loads the dylib end to end.

### Installers and version

- **The version lives in one place**: `aero --version` reads `Cargo.toml`, but the installer banner, the Docker `LABEL`, the Windows installer titles and the release links each kept their own copy. The Docker label was still 1.2.0 on an image that ships 1.2.6, the zh README still pointed at a 1.2.5 zip, and both Unix installers wrote the number into a heredoc.
- `scripts/version.sh` reads `[workspace.package] version` from the root `Cargo.toml`. `--sync` rewrites the spots that cannot derive it — Docker `ARG` and build line, InnoSetup `AppVersion`, batch titles and banners, README release URLs, the release workflow default tag. `--check` diffs each of them. It also insists every crate uses `version.workspace = true`, that `Cargo.lock` agrees, and that no install script grows a hardcoded number.
- The Unix installers ask the binary they just copied what it is. Docker declares the `ARG` above the first `FROM`, so the download URL, the `LABEL` and the image tag come from one value, and the image build fails when the downloaded binary does not report that version.
- **`install_linux.sh` checks what it installed**: it takes `--binary` for a local `target/release/aero`, and falls back to `../target/release/aero` when run straight from the source tree. It refuses to finish when the copied binary cannot report a version, and creates `~/.profile` when a fresh account has no rc file. The header now says what the machine needs — glibc, gcc and binutils for `run` and `build`, no LLVM. A missing gcc is mentioned right after install instead of turning up later as "cannot start linker".
- **`scripts/smoke_linux.sh` is the out-of-box check**: it installs into a throwaway prefix under a throwaway `HOME`, or unpacks a release tarball with `--package`. Then it runs `aero --version`, `aero run examples/hello.aero` and `aero build`, and executes the binary the build produced. `--version` is compared against `Cargo.toml`, so a release asset built from the wrong tree shows up here too. Nothing touches the real home or the repo.
- **The release fails early when the version drifted**: the release workflow runs `version.sh --check` before the matrix starts — one Ubuntu job, no LLVM, seconds instead of the hour the build takes. `build` depends on it, so a tag with a stale README URL or an installer banner from the last release does not get as far as uploading assets. After the Linux build there is a second pass with `--aero target/release/aero`.
- **The shell installers come out of the tarball executable**: `install_linux.sh`, `install_macos.sh` and the two uninstall wrappers were committed as `0644`, so unpacking gave files that answered `./install_linux.sh` with permission denied; only the `curl | sh` path in the README ever worked. They are `0755` now.

### Notes

- The version is 1.2.7. `scripts/version.sh --sync` moved it in `Cargo.toml` and in every file that repeats it, `--check` is clean, and the release workflow runs that check before the build starts.

## [1.2.6] - 2026-11-14

Patch release. Scope is strictly fixes — no new language surface.

### Fixed
- **`print("%d", i64)` truncation** (user-reported). `%d` / `%i` / `%u` / `%x` / `%X` / `%o`
  are rewritten to 64-bit length modifiers before the call, so 64-bit values are no
  longer truncated to 32 bits. Windows LLP64 makes this mandatory — `long` is 32-bit there.
- **`aero ls` always empty on Windows**: registry root now falls back to `%USERPROFILE%`
  and then `%HOMEDRIVE%%HOMEPATH%` when `HOME` is unset.
- **`--target` silently ignored the OS part**: a cross-OS triple on the host linker now
  fails with a clear `AOT` error and exit code 1 instead of emitting a host binary.
  `--emit-obj` remains the escape hatch for freestanding objects.
- **A cached host binary could satisfy a cross-OS `--target`**: the cross-link check now
  runs before the artifact cache lookup, so an entry written by an older release cannot
  be copied out and reported as a successful build.
- **`aero run` overflowed the stack when a `let` was inside a long-running loop**: stack
  slots now live in one block per function instead of being reserved on every iteration.
  AOT builds were unaffected because `mem2reg` removed those allocas first.
- **Subcommands treated `--help` / `-h` as a file or package name**: every subcommand now
  prints the usage text and exits 0.
- **`aero install` stopped working on a freshly released toolchain**: the index URL is
  pinned to the toolchain version, and `Aero-packages` had no `v1.2.6` release yet. When
  the same-version index is missing, the CLI now falls back to
  `releases/latest/download/packages.json` and says so, instead of failing every install.
- **Windows downloads failed on a schannel revocation check**: curl is retried once with
  `--ssl-no-revoke` before falling back to another host. The previous error message
  ("curl/wget/powershell unavailable or failed") hid the real cause.
- **`uninstall.bat` removed nothing but reported success**: it compared `H:\Aero\`
  (from `%~dp0`) against the `H:\Aero` that `install.bat` writes, so the PATH entry never
  matched. Both sides are now trimmed and the script reports honestly when the entry is
  absent.
- **Closure bodies required a trailing `;`**: a block may now end with a bare expression
  (Rust-style tail expression), with or without the semicolon.
- **Closure capture produced `internal error: variable has no stack slot`**: capturing an
  outer variable is now a compile error with an actionable message.
- **`aero bench` measured dead code**: the generated harness now inserts
  `asm("", "~{memory}")` after each call so O2 dead-code elimination cannot remove the
  benchmarked body.
- **Bare `aero run` in a package printed usage**: it now defaults to the current directory,
  like `aero build`. Bare `aero test` without a `tests/` directory is a no-op success
  rather than exit code 2.
- **Clippy false positive on trailing `return`**: the trailing-return style rule was
  removed; `return expr;` at the end of a block is allowed.

### Fixed — installers and pyext
- **Installer and shell scripts shipped stale version strings** (user-reported):
  `Aero.iss`, `install.bat` / `uninstall.bat` / `update.bat` / `aero_cmd.bat` /
  `aero_env.bat` / `README.txt`, and the Linux/macOS install and uninstall scripts
  still said 1.0.0 / 1.1.0 / 1.2.0 / 1.2.1. All now report 1.2.6.
- **Installer README facts were stale**: `aero.exe` is 67 MB (not 59 MB), the update guide
  names `aero-v1.2.6-windows-x86_64.zip` (not `Aero-*-win64.zip`), the offline VSIX is no
  longer pinned to 1.2.2, and the requirement line no longer claims a static build — the
  PE imports VCRUNTIME140 and UCRT.
- **`--pyext` linked libpython on Linux and macOS**: an extension module must leave
  the CPython symbols undefined so the interpreter resolves them at import time.
  manylinux runtime images ship no shared `libpython`, and linking it on macOS can
  pull a second copy of the interpreter into the process. macOS now passes
  `-undefined dynamic_lookup`; Windows still links its generated import library.
- **Tensor capability text was wrong in both directions**: `matmul` and the
  elementwise / BLAS Level-1 / reduction ops are implemented; autograd and
  `transpose` are not. README and `docs/api/language-api.md` now say so.

### Fixed — silent wrong answers
- **A trailing expression was never used as the return value**: `fn f(a: i64) -> i64 { a + 1 }`
  evaluated `a + 1` and dropped it, so the function silently returned `0`. A block that ends
  with a bare expression now returns that expression; a trailing `;` still means "discard".
- **`match` binding patterns did not exist**: `n => { ... }` was parsed as an enum variant
  and rejected with `no enum defines a variant named n`. A bare identifier starting with a
  lowercase letter is now a binding; an uppercase one stays an enum variant
  (`Nothing => ...`), and `Enum::Variant` is unaffected.
- **A non-`void` function with no `return` silently returned zero**: it is now a compile
  error (`function ... has return type ... but a path through its body reaches the end
  without returning a value`). `extern "C"` declarations are excluded (they have no body).
- **A missing `return` on one branch was still accepted**: `fn f(x: i64) -> i64 { if (x > 0) { return 1; } }`
  compiled and `f(0)` returned `0` without a diagnostic. The check now walks the body
  instead of only asking whether *some* `return` exists: every path must return, an `if`
  must return from both arms, and a `match` must return from all arms and carry a
  `_` / binding arm. A `loop` with no `break` counts as diverging.

### Fixed — language and runtime
- **Unary `~` and `!` did not lex**: `~x` and `!flag` failed with a lexer error. `~` is
  bitwise NOT (integers) and `!` is logical NOT (booleans); both now type-check and lower.
- **`NaN != NaN` returned `false`**: float `!=` used `FloatPredicate::ONE` (ordered, NaN
  yields false) instead of `UNE`. All IEEE comparisons now behave correctly.
- **Zero-argument closures `||` failed to parse**: `||` was always lexed as the logical-or
  operator, so `let f = || -> i64 { 42 };` was a syntax error.
- **Closure `let` locals were reported as captures**: `|x: i64| -> i64 { let y = x * 2; y + 1 }`
  raised `closures cannot capture ...`. Bound locals are now tracked while walking the body.
- **Calling an outer closure inside another closure** gave `internal error: variable has no
  stack slot`; the capture check now also inspects call callees and method receivers.
- **Closure with a value body but no return annotation** gave a confusing
  `print arguments cannot be void function calls`; it now reports that the return type must
  be annotated.
- **`dyn Trait` parameters always type-mismatched**: `unify` had no `(Dyn, Dyn)` case, so
  `expected dyn Area, got dyn Area` appeared. Two trait objects of the same trait now unify.
- **`-> void` was an unknown type**: `fn f(...) -> void` now lowers to `Ty::Void` (identical
  to omitting the return type) across codegen and inference.
- **Arrays of structs were unsupported**: `[Item { .. }, ...]` aborted with
  `array element requires a scalar value`. Array literals now store aggregate elements
  recursively, and array literals take their element type from the elements (not always `i64`).
- **Indexing anything except a variable or an array literal failed**: `bag.items[0]`,
  `f()[1]`, and `t[0][2]` now work for both load and store; aggregate elements keep their
  address so `bag.items[1].field = v` and `arr[i].field` work. Tuples are read with
  `t[0]` / `t[1]`; the `t.0` spelling is not supported.
- **A user enum could not define `Some` / `None` / `Ok` / `Err`**: the prelude matched on
  bare `Some(x)` patterns, so `enum Maybe { Some(i64) }` failed with
  ``variant `Some` is ambiguous (defined by Option, Maybe)``. Prelude patterns are now
  qualified (`Option::Some`, `Result::Ok`, ...), so user enums may reuse those names.
- **Constant out-of-bounds index was silently accepted**: `a[5]` on `[i64; 3]` is now a
  compile error (`index 5 is out of bounds for an array of length 3`).
- **Integer division/remainder by zero silently returned 0**: generated code now prints
  `aero: division by zero (line N)` and aborts (exit code 3).
- **Confusing parser errors**: `let (a, b) = ...` (tuple destructuring) and `(i64) -> i64`
  (function-pointer type) now have dedicated messages instead of `expected identifier` /
  `expected right paren`.

### Fixed — CLI
- **Unknown options were silently ignored**: `aero build f.aero --sharedd` exited 0 and
  produced a host binary. Unknown `-`/`--` options are now hard errors (exit 2).
- **`--target` without a value was silently ignored**: it now errors (exit 2). The same
  applies to `--py-module` / `--py-home` / `--ndk` / `--link-arg` / `-T` / `-e`.
- **Extra positional arguments were silently ignored**: `aero build a.aero b.aero` now errors.
- **`aero run` accepted and ignored `--target`**: it now rejects a non-host target and points
  at `aero build --target <triple>`.

### Fixed — examples
- `examples/generic_test.aero` used `max` as a generic function name, which collides with the
  reserved tensor-reduction builtin; renamed to `bigger`.
- `examples/struct_demo.aero` moved a non-`Copy` struct then used it again; both structs now
  derive `Copy`.

### Documentation
- Added `docs/api/`: language API reference, embedding/ABI reference, HTTP API guide and
  registry protocol.
- `as f64` type errors now point at the `int_to_f64(x)` builtin.
- Removed the never-implemented `mod foo from "..."` syntax from the docs.
- `asm!` corrected to `asm(...)` (call syntax, no `!`).
- Documented that tuples are read with `t[0]` / `t[1]` (`t.0` is not supported) and that
  `arg_count()` excludes the program name. The tuple-destructuring parser error said
  `t.0`; it now says `t[0]`.
- README version and release URLs moved to 1.2.6.

### Tooling
- `scripts/verify.ps1`: 25 end-to-end assertions covering unary operators, NaN comparison,
  closures, struct arrays, `-> void`, `dyn` parameters, CLI argument errors, division by
  zero, constant out-of-bounds indices and every example. Exits 0 only when all pass.

## [1.2.5] - 2026-10-11

### Added — Closures & Pattern Matching
- **Closure v1**: |param: Type| -> Ret { body } syntax supporting both single-expression bodies and multi-statement `{ ... }` block bodies.
- **Match guard expressions**: `match x { pattern if cond => body, ... }` — arbitrary boolean conditions after pattern match.
- **Tuple match patterns**: `(a, b, c)` — sub-patterns recursively evaluate, field bindings auto-register in arm scope. Guards may reference bound fields.
- **Benchmarks Game**: nbody / fannkuch-redux / spectral-norm / binary-trees / mandelbrot — all 5 run correctly, on par with Rust / Go.

### Performance
- Mandelbrot N=2000: Aero 151ms / C 157ms / Rust 158ms / Go 169ms (AMD Ryzen 9 9950X3D),
  one run per implementation; repeat runs of the Aero build land in 147–194ms.

### Fixes
- A bare lowercase identifier in a tuple sub-pattern is now a binding, not an enum variant.
- Bindings from a tuple pattern are visible in the arm body; guards can read them.
- Guards that reference tuple bindings no longer fail with "variable has no stack slot".
## [1.2.4] - 2026-10-03

### Added — bare-metal support
- **Bare-metal targets**. `*-unknown-none` triples
  (`x86_64-unknown-none`, `aarch64-unknown-none`, `riscv64-unknown-none`)
  emit freestanding ELF objects via `--emit-obj`. Object emission is verified
  on all three targets. The object still bundles the standard library, so it
  references libc symbols (`malloc`, `memcpy`, `printf`, …) even when the
  entry function does not use them; linking needs your own linker script plus
  those symbols (`ld.lld -e <entry> --gc-sections` alone is not enough).
- **`#[entry]` entry point**. Marks the kernel entry function so freestanding
  mode has a well-defined start symbol instead of looking for `main`.
- **`#[no_mangle]`** — emits the function under its plain name so the linker
  or bootloader can find it.
- **`#[link_arg]`** — custom linker arguments pass from `--link-arg`
  through to `ld.lld`.
- **`volatile`, `atomic`, `fence` builtins**. `volatile_load` /
  `volatile_store` issue volatile loads and stores; `atomic_*` provide
  compare-exchange and read-modify-write; `fence` / `fence_acq` / `fence_rel`
  emit the corresponding ordering barriers.
- **`asm(...)` inline assembly**. Constraints are validated; writing plain
  `memory` instead of `~{memory}` gives a clear error. Linker arguments are
  now passed to the driver one by one, which fixes iOS as well.

### Fixed
- **riscv64-unknown-none segfault** on Windows. The RISC-V backend was not
  registered in the AOT path; it is now initialized like the other targets.
- **Android cross-linker**: the `_snprintf` symbol alias is now skipped for
  Android, and `snprintf` is resolved directly from bionic libc. The redundant
  `-lc` flag is gone.
- **iOS shared library**: linker arguments were concatenated into single
  strings (`"-arch arm64"`, `"-isysroot /path"`). `Command::arg` does not
  shell-split, so clang received `"-arch arm64"` as one argument and died.
  Split into individual args.
- **Android NDK / CI**: upgraded `android-actions/setup-android` to v4
  (v3 failed with the obsolete `tools` package), pinned NDK 27, added
  `libpolly-22-dev` required by `llvm-sys 221`, and switched LLVM install to
  the `apt.llvm.org` script (Ubuntu noble ships only up to LLVM 20). `brew
  link llvm@22 --force` added on macOS to handle the keg-only formula.

### Changed
- Cross-compile smoke tests (iOS `.dylib`, Android `.so`) green again on CI.
  The two workflows — broken since 2026-09-26 over a mix of distro package
  drift, brew keg-only defaults, and a Rust `Command` footgun — now pass.

### Notes
- This is the first release where Aero can compile a freestanding bare-metal
  kernel from end to end. Stripping unconditional libc symbol declarations
  from freestanding output and pruning the standard library are not part of
  this release.
- `aero-v1.2.4-windows-x86_64.zip` is published with this release.

## [1.2.1] - 2026-09-26

### Fixed
- Arena indexing with a runtime index no longer crashes the process. The
  compiler emitted an unchecked load, so `a.get(i)` with a computed `i` died
  with an access violation instead of reporting anything.
- A function that declares a struct or tuple return type but never returns
  no longer crashes codegen; a zero-initialized aggregate is produced instead.
- Allocating past the end of an arena now reports an arena out-of-bounds error.
  It previously surfaced as "overflowed its stack", which pointed at the wrong
  subsystem.
- Paths containing spaces are accepted by `aero run`, `aero build` and
  `aero check`. The driver split its argument on whitespace before parsing it.
- `aero --version` and `aero --help` work again. Both flags were treated as
  input file names and failed with "no such file".
- LSP: `textDocument/publishDiagnostics` is now well-formed JSON. The message
  was closed incorrectly, so editors discarded every diagnostics push and never
  showed a compile error even though the server produced them.
- Diagnostic wording: a user function shadowing a builtin, an unknown type name,
  and a `self` used as a non-receiver now report the actual problem (D1-D3).
- `HashMap` with a key type other than `i64` reports a readable error naming the
  key type instead of an internal type mismatch.

### Changed
- Documentation aligned with the implementation: operator overloading requires
  the `RHS` and `Output` type arguments (`impl Add<Vec2, Vec2> for Vec2`), and
  `str` has no method syntax — string operations go through the free functions
  (`len(s)`, `substr(s, a, b)`, `str_contains(h, n)`, ...).
- Windows installer package bumped to 1.2.1: new `aero.exe`, version banners in
  `install.bat` / `uninstall.bat` / `update.bat`, and an updated `README.txt`.

### Notes
- `aero-v1.2.1-windows-x86_64.zip` is published with this release. Linux and
  macOS packages are not built yet; use the 1.2.0 installers until those targets
  are rebuilt.

## [1.2.0] - 2026-08-22

### Added
- `aero install` (GitHub ecosystem): fetches and installs Aero packages from the
  GitHub ecosystem repository with recursive dependency resolution, SHA256
  checksum verification, and idempotent installs.
- Version isolation: the package index URL is bound to the toolchain version so
  each Aero release pulls the matching ecosystem packages.
- `#[export]` and shared-library builds (`aero build --shared`).
- M0 milestone: ecosystem packages for the standard library (aero-std),
  networking (aero-tcp/aero-http/aero-web), data (aero-redis/aero-sqlite),
  and crypto (aero-crypto).

### Changed
- Package manager (`aero-pm`) now ships 51 ecosystem packages.
- Native builds and release artifacts for Linux x86_64, macOS x86_64/arm64,
  and Windows x86_64.
- `aero install` handles multi-package installs (e.g. aero-web then aero-sqlite)
  without missing dependencies.

### Fixed
- `aero install` correctly inserts dependencies into `Aero.toml` even when
  `[dependencies]` is the last table in the file.
- `pack.sh` generates valid JSON for the dependency tree (no parse failures).
- `aero-sqlite` ships self-contained `libsqlite3.a` with relative FFI paths so
  installs work on any machine without a C toolchain.
- Installer package naming `aero-<version>-windows-x86_64.zip` with SHA256
  checksums published on the release page.

## [0.1.1] - 2026-08-11

### Added
- File IO builtins (M1.2): `read_file(path) -> str` reads a whole file (empty
  string on failure); `write_file(path, contents) -> i64` writes and returns
  the byte count (-1 on failure). Built on the existing libc bridge.
- Command-line argument builtins (M1.2): `arg_count() -> i64` and
  `arg(i) -> str` (empty string when out of range). The AOT entry point now
  uses the standard C signature `main(argc, argv)`; JIT runs with no arguments.
- Integration tests for file IO and CLI arguments (standalone exe with args).

### Changed
- `main` signature: `main()` -> `main(argc, argv)`.
- Version bump 0.1.0 -> 0.1.1 (workspace, `aero-hir`, and the `aero new`
  package template).

## [0.1.0] - 2026-08-11

### Added
- Initial release: lexer, parser, HIR with type inference and borrow checking,
  LLVM codegen (JIT + AOT), package manager (`aero new/build/run/test`), FFI
  (`extern "C"` + `[link]`), and the string system.
- VS Code extension (`aero-lang`) with syntax highlighting and one-key
  run/build in the integrated terminal.
- Open-sourced on GitHub (`SereinCin/aero-lang`).
