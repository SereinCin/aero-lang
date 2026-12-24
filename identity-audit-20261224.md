# 1.2.7 提交身份审计与清理

日期：2026-12-24
范围：`SereinCin/aero-lang`、`SereinCin/aero-book` 的全部远端 refs（main、tags、`1.2.7/*`、`trae/*`）。
`aero-lang-vscode` 未触碰。

## 目标身份

统一改写为：

```
SereinCin <263711808+SereinCin@users.noreply.github.com>
```

依据：

- GitHub API `users/SereinCin` 返回 `id = 263711808`、`login = SereinCin`，把 id 与 login 拼起来正是这个 noreply 地址，即 GitHub 为该账号生成的地址，不是推测。
- 该地址是 TRAE 介入之前最主要的作者身份：45 个 commit，时间跨 2026-10-06 至 2026-12-23，也就是本次 1.2.7 工作开始前最后一个仍在使用的身份。
- 同一仓库里另有 `serein@aeroos.dev`（31 个，止于 2026-10-04）、`263711808+user@users.noreply.github.com`（36 个，止于 2026-10-03）等历史身份，均属用户本人，未改写。
- `serein@example.com`（16 个）是本次 1.2.7 会话里我误用的占位地址（example.com 为保留域名），与 TRAE 身份同批改掉，避免留下第二个假身份。若不希望改动这 16 个，可用备份还原后重做。

## 结果

| 项目 | aero-lang | aero-book | AeroOS |
| --- | --- | --- | --- |
| 改写前 main | `af946581f70828546c0ebc142cebbf91789b2989` | `3fdfed948a35bf01f2b891faaee3c57fe1f9d8fa` | `c22e28567c45dbd9cc802bef63dc01ff932782bc` |
| 改写后 main | `8e088c64a112f56a1586bb7ac5bdd1fade49c62d` | `deda4388b874147b0783f9aa1cf577e3b1ebc08b` | `ca3b6734471364643fe822fed5cfdc5553866df2` |
| 根树是否一致 | 一致（`e112957`） | 一致（`be6706c`） | 一致（`c5f8f18`） |
| 改写 commit 数 | 76（main 历史 64，已删除分支独有 12） | 1 | 3 |
| 重建 tag | `v1.2.7` → `03d6efc`，指向 `8e088c6`，tagger 已改为用户身份 | — | 轻量 tag `26R1` 重指 `78ee3e8` |
| 删除分支 | 26 个（18 个 `1.2.7/*` + 8 个 `trae/agent-*`） | 2 个（`1.2.7/docs`、`trae/agent-57f80d67`） | 2 个 `trae/agent-*` |

所有改写都只动 author / committer 的姓名与邮箱，提交说明与作者时间、提交时间逐条保留；根树与父关系未变，代码内容零改动。三个仓库都没有 `Co-authored-by`、`Signed-off-by` 之类的 trailer，msg-filter 跑过一遍确认没有可删的行。

备份（可完整还原改写前的所有 refs）：

```
/home/trae/identity-backup-20261224/aero-lang-all-refs.bundle
/home/trae/identity-backup-20261224/aero-book-all-refs.bundle
/home/trae/identity-backup-20261224/aero-lang-refs-before.txt
/home/trae/identity-backup-20261224/aero-book-refs-before.txt
```

## aero-lang：被改写的 commit

`old` 是公开过的旧 SHA，改写后已从远端消失；`new` 是当前 main 上的对应 commit。标 `(branch deleted)` 的提交只存在于已删除的临时分支，备份 bundle 里能找到。

| old | new | date | author (before) | committer (before) | field | subject |
| --- | --- | --- | --- | --- | --- | --- |
| af94658 | 8e088c6 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | 版本号升到 1.2.7 |
| 2b41e83 | 31903ef | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | 把 1.2.7 发布说明补齐 |
| 14f9403 | c407cc7 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | bring in the changelog |
| 9620db0 | 61cd26c | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | write the 1.2.7 changelog |
| fbae419 | 3a4a896 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | print the skip reasons on the windows leg |
| b4278c9 | 70f9fb0 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | say out loud that aero-regex does not work on windows |
| ed49ff3 | c16e9c1 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | let a package ship one library per os |
| 58350c4 | ba04c06 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | find the ucrt64 prefix instead of assuming it |
| 7991709 | b1923c8 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | print where the windows toolchain actually landed |
| ce1bc5b | 4680582 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | let either gcc find the ucrt64 import libs |
| f2bd369 | 3d9e33e | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | hand the windows leg a windows-shaped PATH |
| baf5a34 | eaa582d | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | make the windows leg actually use the ucrt64 toolchain |
| 24895af | f5efde2 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | install sqlite3 and curl for the windows leg |
| 9e35d8d | 1802df5 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | run the full workspace suite on windows as well |
| 9600429 | 00715f1 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | give the dylib an @rpath install name on darwin |
| f5d13f6 | 232f71d | 2026-12-23 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | merge net-linux: aero-net over posix sockets plus loopback tests |
| e36c035 | 2f296c4 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | run the aero-net package tests from cargo test too |
| 3ab2f3e | b77143d | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | give aero-net a loopback test package |
| 52ff4db | 63a089a | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | give aero-net a posix socket path so it runs on linux |
| 7b1b7ee | 3cb71ba | 2026-12-23 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | merge core-remaining: tests for the six remaining core packages |
| 3c2fab3 | df5e1da | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | run the six remaining core package tests from cargo test |
| 0102c7f | e976597 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | test the aero-test helpers themselves |
| 99d77ec | a513141 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | cover aero-time formatting boundaries and negative inputs |
| c55a710 | 21d2b68 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | check aero-logger's prefixes and indentation line by line |
| 8be9dc6 | e9e9ba2 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | test aero-io with a checked-in fixture and a missing file |
| 4788c55 | 68ff756 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | test aero-crypto against the nist sha-256 vectors and the error paths |
| 0be35aa | c1cc9fe | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | give aero-collections a test program for the stack and the ring buffer |
| 4e8dadb | 0335704 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | use !cond in assert_true, bool == false doesn't typecheck |
| 4bd403f | eb20fb0 | 2026-12-23 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | give cpp asm labels the mach-o underscore so keyword-named exports link on macos |
| 2541e5b | c17a36d | 2026-12-23 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | rename the c and cpp interop fixture function so it needs no asm label |
| 7532a42 | 31c4a82 | 2026-12-23 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | run the interop tests on windows and macos too |
| f0ef6f9 | 3bec9cf | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | merge ci-interop: install libcurl for the http package tests |
| f653018 | ad9e7bc | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | install libcurl for the http package tests |
| 525e41f | d3ba921 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | merge install-version: keep the version in one place and make the installers checkable |
| ab2492e | 7b22bdc | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | the shell installers come out of the tarball non-executable |
| da3d26a | 37bb8a9 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | fail the release early when the version drifted |
| fb3ba58 | 5e64bb0 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | make the linux install something you can prove works |
| adfad91 | 120eb14 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | keep the version in one place, let everything else derive it |
| 977038e | 0668d2b | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | merge ci-interop: run the whole test suite on linux and add the interop tests |
| 24b40f6 | 3c66aba | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | run the whole test suite on linux |
| 578baa8 | 12e553b | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | run the bindings from the cli tests |
| b372c98 | 24e2eb1 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | count every covered statement once |
| 3afe3ad | 1234b26 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | let the windows-only checks stay on windows |
| 6b0f1a6 | ed21031 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | merge core-data: parse csv and toml properly, capture regex groups, and test the data packages |
| 626b7fc | 943fafa | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | run the csv, toml and regex package tests from cargo test too |
| 40a756e | 26b2372 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | capture regex groups and drop the link flag that broke every consumer |
| 796aca8 | a8a4854 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | read toml sections and typed values instead of one line at a time |
| 49fc27a | dcee75b | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | parse csv fields properly instead of splitting on commas |
| 98d0bda | 871e9ea | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | merge stdlib-json-http: parse real json, read the http body, and run the package tests from cargo test |
| 72ed38c | 46975d0 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | document the json node table and the http body accessor |
| b3a5436 | 175af3e | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | run the core package tests from cargo test |
| ed3d018 | b74ed71 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | read the response body in aero-http instead of dropping it on stdout |
| cb35383 | 3cf3f4c | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | parse real json in aero-json instead of handing back null |
| b3a57ef | aafe181 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | merge toolchain-lsp: count columns in utf-16 and report clippy columns in bytes |
| d8c2e43 | 71e9621 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | report clippy columns in bytes so the caret lines up on chinese lines |
| 757fa32 | bf17457 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | line the diagnostic caret up with chinese text instead of the byte column |
| 2bcdb2f | b868b15 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | count lsp columns and offsets in utf-16 so chinese lines land right |
| a98c055 | e331598 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | merge frontend-syntax: treat elif as else if and let conditions skip the parentheses |
| 1ff267c | 5f32420 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | treat elif as else if |
| d90bb43 | a5becdb | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | let if/while/for conditions skip the parentheses |
| c51bc3b | 40c46dd | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | merge codegen-vec-layout: pad struct fields in aero_size so vec elements keep the abi stride |
| 25d7a44 | a1dd0e1 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | add a jit smoke test for vec of mixed structs |
| 0609dc0 | dc6e492 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | pad struct fields in aero_size so vec elements keep the abi stride |
| 8ee2d5b | 6eccb8d | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | don't call _snprintf and _putenv_s outside windows |
| 6a12a1b | (branch deleted) | 2026-12-24 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| c3f3ce2 | (branch deleted) | 2026-12-24 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| 9607fc7 | (branch deleted) | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | author+committer | write the 1.2.7 changelog |
| f018914 | (branch deleted) | 2026-12-23 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| 40c9172 | (branch deleted) | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| ba0a96f | (branch deleted) | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| 6b5ec00 | (branch deleted) | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| 0fee885 | (branch deleted) | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| 32957b9 | (branch deleted) | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| 97c0665 | (branch deleted) | 2026-12-19 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| 3d4d7ec | (branch deleted) | 2026-12-19 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |
| fc3f17b | (branch deleted) | 2026-12-19 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | author+committer | feat: update workspace |

## aero-book：被改写的 commit

| old | new | date | author (before) | committer (before) | field | subject |
| --- | --- | --- | --- | --- | --- | --- |
| 3fdfed9 | deda438 | 2026-12-20 | SereinCin <sereincin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | committer | cover for, const fn, union and pub, and bring the book onto 1.2.7 |

## S3r3in

contributors 里的 `S3r3IN` 对应 GitHub 账号 `Serein`（`id = 1193202`，账号名显示为 `s3r3in`），它的提交邮箱是旧式 `serein@users.noreply.github.com`。三个仓库里只有 AeroOS 用到这个邮箱，共 2 个 commit，已连同它们的父子链一起映射到 `SereinCin`。另有一个 id `77938425` 的 `S3R3IN` 账号，在三个仓库里没有任何提交。

AeroOS 改写的 3 个 commit：

| old | new | date | author (before) | committer (before) | subject |
| --- | --- | --- | --- | --- | --- |
| c22e285 | ca3b673 | 2026-10-05 | SereinCin <serein@users.noreply.github.com> | SereinCin <serein@users.noreply.github.com> | docs: add AI-training framing; rename history timeline to 'History & Training Log' |
| 5c1fe03 | c2a8bd7 | 2026-10-05 | SereinCin <serein@users.noreply.github.com> | SereinCin <serein@users.noreply.github.com> | docs: update AI collaboration ratio to 55% |
| 302cb7b | （branch deleted） | 2026-12-24 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent <solo-agent@trae.ai> | feat: update workspace |

## 保留但未改的身份

这些是用户本人或历史协作者，按要求不动：

- `Serein <263711808+user@users.noreply.github.com>`、`SereinCin <serein@aeroos.dev>`、`SereinCin <SereinCin@users.noreply.github.com>`、`SereinCin <sereincin@users.noreply.github.com>`
- `SereinStudio-CN <3903822245@qq.com>`、`SereinTeam <SereinTeam.hk@outlook.com>`、`SereinTeam <3903822245@qq.com>`、`AeroStudio-CN <team@aerostudio.dev>`、`AeroStudio-CN <studio@aeroos.dev>`
- `Ay_Xy <ay_xy@contributors.dev>`（外部贡献者）
- `Aero Bot <aero-bot@example.com>`、`GitHub <noreply@github.com>`（合并提交）

## 协作者与 contributors

三个仓库的 collaborator 只有 `SereinCin` 一个（`affiliation=all` 也是），S3r3in 从来不是协作者，所以没有需要移除的权限。

改写后 API 实际返回：

| 仓库 | contributors |
| --- | --- |
| aero-lang | SereinCin 99 |
| aero-book | SereinCin 24 |
| AeroOS | Serein 2（GitHub 缓存，最多 24 小时；该账号已无对应提交） |

## Release

`v1.2.7` Release 未删除，9 个产物齐全，`target_commitish` 仍是 `main`，tag 已指向新 commit `8e088c6`。tag 变更后 release 工作流重跑了一遍，四条构建腿、checksums、docker 全部 success，产物已按新 tag 重新生成。

Release 作者是 `github-actions[bot]`（Bot 类型），不是个人账号。GitHub 的 Release 作者取创建它的 token 身份，无法改成用户本人；这不影响 commit 与 tag 的署名。

## 清不掉的残留

- `aero-lang` 的 `refs/pull/2/head`、`refs/pull/3/head`、`refs/pull/4/head`、`refs/pull/5/head` 仍指向改写前的 commit。这些 ref 是 GitHub 为已合并 PR 保留的只读引用，git 推不上去也删不掉，PR 页面的 Commits 列表因此还能看到旧署名。
- 旧 commit 对象在 GitHub 侧仍然可按 SHA 访问，直到 GitHub 自己回收。要彻底清掉这两项只能开 support ticket。

