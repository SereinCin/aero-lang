# 提交身份清理报告（aero-lang / aero-book / AeroOS）

日期：2026-12-24
范围：三个仓库的全部远端 refs —— `main`、所有 tags、所有 `1.2.7/*` 与 `trae/*` 分支。
`aero-lang-vscode` 未触碰。

## 统一后的身份

```
SereinCin <263711808+SereinCin@users.noreply.github.com>
```

依据：

- PAT 调 `gh api user` 得到 `login = SereinCin`、`id = 263711808`；把 id 与 login 拼起来正好是上面的 noreply 地址，这是 GitHub 为该账号生成的地址，不是猜的。
- `gh api user/emails` 返回三个可用邮箱：`3903822245@qq.com`（primary）、`serein01studio@qq.com`、`SereinTeam.hk@outlook.com`。这三个地址在 GitHub 上都归属同一个账号，但历史上从未以 `SereinCin` 名义提交过（qq 邮箱是以 `SereinStudio-CN` / `SereinTeam` 名义出现的）。因此统一身份用账号自己的 noreply 地址，既对得上账号，也不额外暴露邮箱。
- 该地址本来就是 TRAE 介入前的主力身份（45 个 commit，2026-10-06 至 2026-12-23）。

## 被归并的旧身份

| 旧身份 | aero-lang | 说明 |
| --- | --- | --- |
| `traeagent <traeagent@users.noreply.github.com>` | 29 | TRAE |
| `trae-solo-agent <solo-agent@trae.ai>` / `trae-solo-agent [origin=trae_team]` | 19 + 76（committer） | TRAE |
| `SereinCin <serein@example.com>` | 16 | 本次会话里我误用的占位地址 |
| `Serein <263711808+user@users.noreply.github.com>` | 36 | 旧身份 |
| `SereinCin <serein@aeroos.dev>` | 31 | 旧身份 |
| `AeroStudio-CN <team@aerostudio.dev>` | 15 | 团队旧名 |
| `SereinStudio-CN <3903822245@qq.com>`、`SereinTeam <3903822245@qq.com>`、`SereinTeam <SereinTeam.hk@outlook.com>` | 12 + 2 + 2 | 团队旧名 |
| `Aero Bot <aero-bot@example.com>` | 1 | 早期脚本身份 |

AeroOS 另有 `serein@users.noreply.github.com`（旧式 noreply，GitHub 上归属账号 `Serein`，账号名显示 `s3r3in`，id 1193202）2 个 commit；另有一个 id 77938425 的 `S3R3IN` 账号，在三个仓库都没有提交。

保留未改的只有两类：外部贡献者 `Ay_Xy <ay_xy@contributors.dev>`（2 个 commit），以及网页合并产生的 committer `GitHub <noreply@github.com>`。

## 最终状态

| 仓库 | main | tags | 分支 |
| --- | --- | --- | --- |
| aero-lang | `d63af9ca7c77d88746c41e15065445e416903856` | `v1.1.0` `9f90a3a`、`v1.1.2` `6b0f094`、`v1.2.0` `a60dfb5`、`v1.2.1` `0d631b4`、`v1.2.4` `dc89a00`、`v1.2.5` `c61159b`、`v1.2.6` `938f167`、`v1.2.7` `23607de`（指向 `d63af9c`） | 只剩 `main` 与 `1.2.7/m1-crt-symbols`（`38e273a`，改写后保留） |
| aero-book | `12bd790b37bfa86598865ee10755934494b3497b` | 无 | 只剩 `main` |
| AeroOS | `1fada428065201701a5f1e1cb5fb595ff395f2bf` | `26R1` `6f07f9e`（轻量 tag） | 只剩 `main` |

- 三个仓库的根树改写前后完全一致，改写只动 author / committer 的姓名与邮箱，提交说明、作者时间和提交时间逐条保留。
- 注解 tag `v1.2.4`–`v1.2.7` 全部用用户身份重建 tagger，说明沿用 `release: Aero X`，tagger 时间保留原值；`v1.1.0`–`v1.2.1` 是轻量 tag，直接重指。
- 删除的分支：aero-lang 26 个（18 个 `1.2.7/*` + 8 个 `trae/agent-*`）、aero-book 2 个、AeroOS 2 个。
- 三个仓库都没有 `Co-authored-by` 之类的 trailer，msg-filter 跑过确认无可删行。

## 改写 commit 明细

`old` 是公开过的旧 SHA，现在都从远端消失；`new` 是当前对应 commit。

| repo | old | new | date | author (before) | committer (before) | subject |
| --- | --- | --- | --- | --- | --- | --- |
| aero-lang | af94658 | d63af9c | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | 版本号升到 1.2.7 |
| aero-lang | 2b41e83 | 6f60ec9 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | 把 1.2.7 发布说明补齐 |
| aero-lang | 14f9403 | 3f131ad | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | bring in the changelog |
| aero-lang | 9620db0 | cbb3d8d | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | write the 1.2.7 changelog |
| aero-lang | fbae419 | bc4ff34 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | print the skip reasons on the windows leg |
| aero-lang | b4278c9 | bba1931 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | say out loud that aero-regex does not work on windows |
| aero-lang | ed49ff3 | 4b818f7 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | let a package ship one library per os |
| aero-lang | 58350c4 | 23b635f | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | find the ucrt64 prefix instead of assuming it |
| aero-lang | 7991709 | 462344d | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | print where the windows toolchain actually landed |
| aero-lang | ce1bc5b | 0a84e98 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | let either gcc find the ucrt64 import libs |
| aero-lang | f2bd369 | 019ed49 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | hand the windows leg a windows-shaped PATH |
| aero-lang | baf5a34 | 92484bb | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | make the windows leg actually use the ucrt64 toolchain |
| aero-lang | 24895af | 2dd1b61 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | install sqlite3 and curl for the windows leg |
| aero-lang | 9e35d8d | 5832ef3 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | run the full workspace suite on windows as well |
| aero-lang | 9600429 | 1ce9bb0 | 2026-12-24 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | give the dylib an @rpath install name on darwin |
| aero-lang | f5d13f6 | ea37f66 | 2026-12-23 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge net-linux: aero-net over posix sockets plus loopback tests |
| aero-lang | e36c035 | 10ea605 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | run the aero-net package tests from cargo test too |
| aero-lang | 3ab2f3e | aa5f2cb | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | give aero-net a loopback test package |
| aero-lang | 52ff4db | ae88aa2 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | give aero-net a posix socket path so it runs on linux |
| aero-lang | 7b1b7ee | 71e9a71 | 2026-12-23 | SereinCin <serein@example.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge core-remaining: tests for the six remaining core packages |
| aero-lang | 3c2fab3 | 57f006d | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | run the six remaining core package tests from cargo test |
| aero-lang | 0102c7f | 55bfbdd | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | test the aero-test helpers themselves |
| aero-lang | 99d77ec | 5a5e537 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | cover aero-time formatting boundaries and negative inputs |
| aero-lang | c55a710 | 8bcc49a | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | check aero-logger's prefixes and indentation line by line |
| aero-lang | 8be9dc6 | 388c2c2 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | test aero-io with a checked-in fixture and a missing file |
| aero-lang | 4788c55 | b92cb37 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | test aero-crypto against the nist sha-256 vectors and the error paths |
| aero-lang | 0be35aa | 9896a59 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | give aero-collections a test program for the stack and the ring buffer |
| aero-lang | 4e8dadb | 82fcf0b | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | use !cond in assert_true, bool == false doesn't typecheck |
| aero-lang | 4bd403f | 4366c39 | 2026-12-23 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | give cpp asm labels the mach-o underscore so keyword-named exports link on macos |
| aero-lang | 2541e5b | a2ae2d8 | 2026-12-23 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | rename the c and cpp interop fixture function so it needs no asm label |
| aero-lang | 7532a42 | 8e37ca7 | 2026-12-23 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | run the interop tests on windows and macos too |
| aero-lang | f0ef6f9 | d480007 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge ci-interop: install libcurl for the http package tests |
| aero-lang | f653018 | a8eb2b4 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | install libcurl for the http package tests |
| aero-lang | 525e41f | 20969df | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge install-version: keep the version in one place and make the installers checkable |
| aero-lang | ab2492e | 141165f | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | the shell installers come out of the tarball non-executable |
| aero-lang | da3d26a | 4058ffd | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | fail the release early when the version drifted |
| aero-lang | fb3ba58 | 41b203d | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | make the linux install something you can prove works |
| aero-lang | adfad91 | 6036ffd | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | keep the version in one place, let everything else derive it |
| aero-lang | 977038e | 1dfe950 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge ci-interop: run the whole test suite on linux and add the interop tests |
| aero-lang | 24b40f6 | 67d0b34 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | run the whole test suite on linux |
| aero-lang | 578baa8 | e902d72 | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | run the bindings from the cli tests |
| aero-lang | b372c98 | a368ede | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | count every covered statement once |
| aero-lang | 3afe3ad | ffbb65f | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | let the windows-only checks stay on windows |
| aero-lang | 6b0f1a6 | 6c17ce6 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge core-data: parse csv and toml properly, capture regex groups, and test the data packages |
| aero-lang | 626b7fc | dc598a1 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | run the csv, toml and regex package tests from cargo test too |
| aero-lang | 40a756e | 82a4f07 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | capture regex groups and drop the link flag that broke every consumer |
| aero-lang | 796aca8 | d0a065a | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | read toml sections and typed values instead of one line at a time |
| aero-lang | 49fc27a | 36e08bd | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | parse csv fields properly instead of splitting on commas |
| aero-lang | 98d0bda | aa11391 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge stdlib-json-http: parse real json, read the http body, and run the package tests from cargo test |
| aero-lang | 72ed38c | dd57b84 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | document the json node table and the http body accessor |
| aero-lang | b3a5436 | 3309b01 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | run the core package tests from cargo test |
| aero-lang | ed3d018 | 040bdf4 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | read the response body in aero-http instead of dropping it on stdout |
| aero-lang | cb35383 | cfc1bbe | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | parse real json in aero-json instead of handing back null |
| aero-lang | b3a57ef | 498ecc9 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge toolchain-lsp: count columns in utf-16 and report clippy columns in bytes |
| aero-lang | d8c2e43 | 27286d7 | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | report clippy columns in bytes so the caret lines up on chinese lines |
| aero-lang | 757fa32 | 81d2d1e | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | line the diagnostic caret up with chinese text instead of the byte column |
| aero-lang | 2bcdb2f | 844491f | 2026-12-20 | trae-solo-agent <solo-agent@trae.ai> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | count lsp columns and offsets in utf-16 so chinese lines land right |
| aero-lang | a98c055 | b912b3d | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge frontend-syntax: treat elif as else if and let conditions skip the parentheses |
| aero-lang | 1ff267c | 06a9f2e | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | treat elif as else if |
| aero-lang | d90bb43 | debff6e | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | let if/while/for conditions skip the parentheses |
| aero-lang | c51bc3b | 43d1fb2 | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | merge codegen-vec-layout: pad struct fields in aero_size so vec elements keep the abi stride |
| aero-lang | 25d7a44 | a29c84d | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | add a jit smoke test for vec of mixed structs |
| aero-lang | 0609dc0 | dd941ba | 2026-12-20 | SereinCin <263711808+SereinCin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | pad struct fields in aero_size so vec elements keep the abi stride |
| aero-lang | 8ee2d5b | a0b311f | 2026-12-20 | traeagent <traeagent@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | don't call _snprintf and _putenv_s outside windows |
| aero-book | 3fdfed9 | 12bd790 | 2026-12-20 | SereinCin <sereincin@users.noreply.github.com> | trae-solo-agent [origin=trae_team] <solo-agent@trae.ai> | cover for, const fn, union and pub, and bring the book onto 1.2.7 |
| AeroOS | c22e285 | 1fada42 | 2026-10-05 | SereinCin <serein@users.noreply.github.com> | SereinCin <serein@users.noreply.github.com> | docs: add AI-training framing; rename history timeline to 'History & Training Log' |
| AeroOS | 5c1fe03 | f982e57 | 2026-10-05 | SereinCin <serein@users.noreply.github.com> | SereinCin <serein@users.noreply.github.com> | docs: update AI collaboration ratio to 55% |

## API 实际结果

| 接口 | 结果 |
| --- | --- |
| `repos/SereinCin/aero-lang/contributors` | `SereinCin` |
| `repos/SereinCin/aero-book/contributors` | `SereinCin` |
| `repos/SereinCin/AeroOS/contributors` | `Serein`（缓存，见下） |
| `repos/SereinCin/aero-lang/commits?per_page=100` | 100/100 条都是 `SereinCin <263711808+SereinCin@users.noreply.github.com>`，`author.login = SereinCin` |
| `repos/SereinCin/aero-book/commits?per_page=100` | 24/24 条同样 |
| `repos/SereinCin/AeroOS/commits?per_page=100` | 24/24 条同样 |

AeroOS 的 contributors 仍返回 `Serein`，但该仓库的 commit 列表已经一条都不归属它。这是 GitHub 的 contributors 缓存，最多 24 小时刷新；24 小时后如果还在，才是真的没清干净。

三个仓库的 collaborator 只有 `SereinCin`（`affiliation=all` 也是），S3r3in 从来不是协作者，没有需要撤销的权限。

## 改写后仍存在的残留

- `aero-lang` 的 `refs/pull/2/head`、`refs/pull/3/head`、`refs/pull/4/head`、`refs/pull/5/head` 仍指向改写前的 commit。这四个 ref 是 GitHub 给已合并 PR 保留的只读引用，git 推不上去也删不掉，所以 PR 页面的 Commits 列表里还能看到旧署名。
- 旧 commit 对象在 GitHub 侧仍可按 SHA 直接访问，直到 GitHub 自己回收；`refs/pull/*` 与旧对象这两项只能靠 support ticket 彻底删除。
- `v1.2.7` Release 的作者是 `github-actions[bot]`（Bot）。GitHub 用创建 Release 的 token 决定作者，改不了，也不影响 commit 与 tag 的署名。

## 备份

改写前的完整 refs 都打包在下面，可离线还原：

```
/home/trae/identity-backup-20261224/aero-lang-all-refs.bundle
/home/trae/identity-backup-20261224/aero-book-all-refs.bundle
/home/trae/identity-backup-20261224/aero-lang-refs-before.txt
/home/trae/identity-backup-20261224/aero-book-refs-before.txt
```

AeroOS 改写前的 main 是 `c22e28567c45dbd9cc802bef63dc01ff932782bc`，tag `26R1` 是 `78ee3e8f0becab446966efc38308d304f7c74de2`。
