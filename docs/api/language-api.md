# Aero 语言 API 参考

> 对应版本：Aero 1.2.6
> 本文只收录已实现并经过验证的接口；未实现或仅部分实现的能力列在「已知限制」里。

---

## 1. 类型系统

| 类型 | 说明 |
|---|---|
| `i32` / `i64` | 有符号整数；整数字面量默认 `i64` |
| `f32` / `f64` | 浮点；浮点字面量默认 `f64` |
| `bool` | 布尔 |
| `char` | Unicode 码位（32 位） |
| `str` | 不可变 C 字符串（`i8*`，NUL 结尾） |
| `String` | 堆分配可增长字符串，布局 `{ data: i8*, len: i64, cap: i64 }`，`data[len]` 恒为 NUL |
| `Vec<T>` | 堆分配可增长向量，布局同 `String` |
| `Box<T>` | 单指针智能指针，`Box::new(v)` 分配并拷贝 |
| `[T; N]` | 编译期定长数组 |
| `(T1, T2, ...)` | 元组 |
| `&T` / `&mut T` | 引用，支持可选命名生命周期 `'a` |
| `*T` | 裸指针 |
| `arena(N)` | 字节容量为 N 的 arena 分配器 |
| `tensor<D1xD2x...>` | 编译期固定形状的张量 |
| `struct` / `union` / `enum` | 名义类型；`union` 字段共享存储，布局取最大字段 |
| `Name<Arg...>` | 泛型结构体/枚举实例，如 `Vec<i64>`、`Maybe<i64>` |
| `dyn Trait` | trait object（胖指针 `{ data, vtable }`） |
| `(T1, ...) -> R` | 函数签名 |

---

## 2. 内置函数（builtin）

直接由编译器识别、无需导入。返回 `void` 表示该调用只能作为语句使用。

### 2.1 断言

```aero
assert(cond: bool) -> void
assert_eq(a: i64, b: i64) -> void
```

### 2.2 字符串（`str`）

```aero
len(s: str) -> i64
substr(s: str, start: i64, end: i64) -> str   // 截取 [start, end)，end 是下标不是长度
str_to_int(s: str) -> i64
str_contains(haystack: str, needle: str) -> bool
str_find(haystack: str, needle: str) -> i64
str_cmp(a: str, b: str) -> i64
str_free(s: str) -> void
int_to_str(n: i64) -> str
format(fmt: str, ...) -> str      // printf 风格，返回新分配的 str
```

`str_find` 返回首次出现位置；`str_cmp` 返回 `<0` / `0` / `>0`。

### 2.3 UTF-8

```aero
utf8_len(s: str) -> i64      // 码位数量，不是字节数
utf8_at(s: str, i: i64) -> i64  // 第 i 个码位；越界返回 -1
```

### 2.4 数值转换

```aero
int_to_f64(n: i64) -> f64
```

> **注意**：`as` 关键字在 Aero 中只用于 `expr as dyn Trait` 装箱，**不是**通用数值转换。`f64 -> i64` 目前没有内置函数。
> 打印 64 位整数请用 `%lld`，不要用 `%d`：
> ```aero
> print("%lld\n", big_value);
> ```
> 1.2.6 起 `print` 会自动把 `%d/%i/%u/%x/%X/%o` 重写为 64 位长度修饰符，但显式写 `%lld` 更清晰。

### 2.5 文件、参数、环境、时间

```aero
read_file(path: str) -> str
write_file(path: str, content: str) -> i64
arg_count() -> i64             // 不含程序名；无额外参数时为 0
arg(i: i64) -> str
rand() -> i64
time() -> i64                 // Unix 秒
get_env(name: str) -> str     // 未设置时返回 ""
set_env(name: str, value: str) -> bool
has_env(name: str) -> bool
file_exists(path: str) -> bool
```

### 2.6 哈希

```aero
str_hash(s: str) -> i64    // FNV-1a
hash_i64(n: i64) -> i64    // splitmix64
```

### 2.7 裸机与并发原语

```aero
volatile_load_i32(p: *i32) -> i32
volatile_store_i32(p: *i32, v: i32) -> void
atomic_load_acquire_i32(p: *i32) -> i32
atomic_store_release_i32(p: *i32, v: i32) -> void
atomic_cmpxchg_i32(p: *i32, expected: i32, desired: i32) -> i32
atomic_fence_acqrel() -> void
```

`void` 的三个（两个 store 加 `atomic_fence_acqrel`）只能作为语句调用。

指针来源只有一个：`extern "C"` 声明返回的指针，或者 `#[export]` 函数的 `*i32` 参数。
`&x` 得到的是引用而不是裸指针，不能直接喂给这些函数。

```aero
extern "C" fn malloc(n: i64) -> *i32 = "malloc";

let p = malloc(4);
volatile_store_i32(p, 5);
print("%d\n", volatile_load_i32(p));   // 5
```

### 2.8 张量

归约（返回值是张量的元素类型，不是固定 `f64`）：

```aero
sum(t: tensor) -> elem    // 所有元素之和
mean(t: tensor) -> elem   // 算术平均
max(t: tensor) -> elem    // 最大元素
min(t: tensor) -> elem    // 最小元素
```

`elem` 为张量创建时指定的元素类型。`tensor(2, 3)` 的元素类型是 `i64`，
所以求出来的是整数；`tensor<f64>(2, 3)` 求出来的才是浮点。整数张量上
`mean` 走整数除法（`[1, 2]` 的 mean 是 `1`，不是 `1.5`）。
```aero
let a = tensor(2, 3);
a[0][0] = 1; a[0][1] = 2; a[0][2] = 3;
a[1][0] = 4; a[1][1] = 5; a[1][2] = 6;
print("%d\n", sum(a));    // 21
print("%d\n", mean(a));   // 3
```

矩阵乘法：

```aero
matmul(a: tensor, b: tensor) -> tensor   // 二维张量相乘，结果形状为 rows(a) x cols(b)
```

逐元素：

```aero
tensor_add(a: tensor, b: tensor) -> tensor
tensor_sub(a: tensor, b: tensor) -> tensor
tensor_mul(a: tensor, b: tensor) -> tensor
tensor_div(a: tensor, b: tensor) -> tensor
tensor_neg(a: tensor) -> tensor
```

BLAS Level-1（`elem` 表示张量元素类型）：

```aero
blas_dot(x: tensor, y: tensor) -> elem        // 点积 x·y
blas_nrm2(x: tensor) -> elem                  // sqrt(sum(x*x))
blas_asum(x: tensor) -> elem                  // sum(|x|)
blas_amax(x: tensor) -> i64                   // |x| 最大元素的下标，0 基
blas_scal(alpha: elem, x: tensor) -> tensor   // 返回 alpha*x 的新张量
blas_axpy(alpha: elem, x: tensor, y: tensor) -> tensor  // 返回 alpha*x + y 的新张量
```

`blas_scal` / `blas_axpy` **不修改入参**，结果放在返回值里：

```aero
let x = tensor<f64>(3);
x[0] = 1.0; x[1] = 2.0; x[2] = 3.0;
let scaled = blas_scal(2.0, x);
print("%f\n", scaled[2]);   // 6.000000，x[2] 仍是 3.0
```

`blas_amax` 返回的是下标而不是数值，取最大值本身请写 `x[blas_amax(x)]`。

张量字面量：

```aero
let a = tensor(3, 4);            // 3x4，元素类型默认 i64
let b = tensor<f64>(3, 4);       // 显式元素类型
a[0][1] = 7;                     // 按 [行][列] 写入
```

> 张量支持：形状由编译期维度决定；逐元素四则、`matmul`、BLAS Level-1、四个归约均已实装。
> **没有**自动微分（autograd）、`transpose`、切片和广播。

### 2.9 内联汇编

```aero
asm("nop", "");
asm("", "~{memory}");           // 编译屏障（bench 使用）
```

第一个参数是汇编模板，第二个是约束字符串。注意是 `asm(...)` 调用形式，**不是** `asm!(...)`。

---

## 3. 标准库包（`aero-registry`）

### aero-collections

```aero
struct Stack
struct Queue

fn stack_new() -> Stack
fn stack_push(s: &mut Stack, val: i64) -> void
fn stack_pop(s: &mut Stack) -> i64
fn stack_peek(s: &mut Stack) -> i64
fn stack_is_empty(s: &mut Stack) -> bool
fn stack_len(s: &mut Stack) -> i64

fn queue_new() -> Queue
fn queue_enqueue(q: &mut Queue, val: i64) -> void
fn queue_dequeue(q: &mut Queue) -> i64
fn queue_is_empty(q: &mut Queue) -> bool
fn queue_len(q: &mut Queue) -> i64
```

### aero-crypto

```aero
fn hex_encode(data: str, len: i64) -> str
fn sha256(input: str) -> str
fn sha256_hash(input: str) -> str
fn xor_obfuscate(data: str, key: str) -> str
fn constant_time_eq(a: str, b: str) -> bool
```

### aero-csv（1.2.0）

`parse_csv` 现在真的按 RFC 4180 读：引号包起来的字段、字段里的 `""` 转义、
字段里换行都能处理。以前是按逗号硬切，`"a,b"` 会被拆成两个字段。

解析结果和 aero-json 一样是扁平的：`CsvDoc` 持有一张字段表，
`row_start[r]` 是第 r 行第一个字段的下标，所以行和列的访问都要过它。

```aero
struct CsvDoc

fn parse_csv(s: str) -> CsvDoc

fn csv_ok(d: &CsvDoc) -> bool
fn csv_rows(d: &CsvDoc) -> i64
fn csv_cols(d: &CsvDoc, row: i64) -> i64
fn csv_cell(d: &CsvDoc, row: i64, col: i64) -> str
fn csv_cell_count(d: &CsvDoc) -> i64
fn csv_record(d: &CsvDoc, row: i64) -> str

fn csv_count_lines(s: str) -> i64
fn csv_get_record(s: str, n: i64) -> str
fn csv_count_fields(record: str) -> i64
fn csv_get_field(record: str, n: i64) -> str
```

`csv_cell` / `csv_cols` 越界返回 `""` / `0`，不崩。
`csv_record` 取的是这一行的原文，引号和字段里的换行都原样保留。

```aero
let d = parse_csv(read_file("data.csv"));
print("%lld 行 %lld 列\n", csv_rows(&d), csv_cols(&d, 0));
print("%s\n", csv_cell(&d, 0, 1));
```

细节：

- 分隔符固定是逗号，换行认 `\n` 和 `\r\n`；字段里的 `\r\n` 会归一成 `\n`。
- 空行跳过，不占一行；引号没闭合时 `csv_ok` 是 `false`，前面完整的行照样能读。
- 收尾引号后面如果还有字符，不报错，直接接到字段后面（比 RFC 宽松）。
- `csv_count_lines` / `csv_get_record` / `csv_count_fields` / `csv_get_field` 签名没变，
  内部都换成走解析器了，所以带引号的数据也能正确处理。

包自己的测试在 `core/aero-csv/tests`：

```bash
cd core/aero-csv/tests
aero run .
```

### aero-http（libcurl FFI，1.2.0）

```aero
struct HttpResponse

fn http_get(url: str) -> HttpResponse
fn http_post(url: str, body: str) -> HttpResponse
fn http_ok(resp: &HttpResponse) -> bool
fn http_body(resp: &HttpResponse) -> str
fn http_error(resp: &HttpResponse) -> str
```

依赖系统 `libcurl`，链接时需 `[link] libs = ["curl"]`。

响应体会被读进 `HttpResponse`，`http_body` 拿到的就是完整的 body（以前是空串，
body 被 libcurl 直接打到 stdout 了）。注意：

- `http_ok` 只表示请求本身跑完了，不代表状态码是 2xx；404 的 body 一样能取到。
- 三个取值函数都收 `&HttpResponse`，同一个响应可以连续取，不会被移动。
- body 按字节读进 `str`，内含 `\0` 会被截断；大响应是逐字节读的，别拿它下大文件。
- 出错时 `http_error` 是 libcurl 的错误描述，成功时是空串。

```aero
let resp = http_get("https://api.example.com/v1/status");
if (http_ok(&resp)) {
    print("%s\n", http_body(&resp));
} else {
    print("request failed: %s\n", http_error(&resp));
}
```

包自己的测试在 `core/aero-http/tests`，需要一个本地服务器：

```bash
cd core/aero-http/tests
python3 server.py 18099 &
AERO_HTTP_TEST_PORT=18099 aero run .
```

### aero-io

```aero
fn read_text_file(path: str) -> str
fn path_exists(path: str) -> bool
fn file_extension(path: str) -> str
fn basename(path: str) -> str
```

### aero-json（1.2.0）

`parse_json` 现在是完整的递归下降解析器，不再是返回 null 的桩。1.2.x 的结构体
不支持自引用字段，所以解析结果不是递归的树，而是一张扁平节点表：`JsonDoc`
持有所有节点，节点之间用下标串起来。取一个对象成员就是
`json_get(&doc, 节点下标, "key")`，返回的是子节点下标，找不到是 `-1`。

```aero
struct JsonNode
struct JsonDoc

fn parse_json(s: str) -> JsonDoc

fn json_ok(d: &JsonDoc) -> bool
fn json_root(d: &JsonDoc) -> i64
fn json_kind(d: &JsonDoc, idx: i64) -> i64
fn json_type_name(d: &JsonDoc, idx: i64) -> str
fn json_is_null(d: &JsonDoc, idx: i64) -> bool
fn json_as_bool(d: &JsonDoc, idx: i64) -> bool
fn json_as_int(d: &JsonDoc, idx: i64) -> i64
fn json_as_float(d: &JsonDoc, idx: i64) -> f64
fn json_as_str(d: &JsonDoc, idx: i64) -> str
fn json_raw(d: &JsonDoc, idx: i64) -> str

fn json_len(d: &JsonDoc, idx: i64) -> i64
fn json_child(d: &JsonDoc, idx: i64, i: i64) -> i64
fn json_key(d: &JsonDoc, idx: i64, i: i64) -> str
fn json_get(d: &JsonDoc, idx: i64, key: str) -> i64
fn json_has(d: &JsonDoc, idx: i64, key: str) -> bool

fn json_get_int(s: str, key: str) -> i64
fn json_get_str(s: str, key: str) -> str
fn json_number(n: i64) -> str
```

`json_kind` 返回 `JSON_NULL` / `JSON_BOOL` / `JSON_INT` / `JSON_FLOAT` /
`JSON_STRING` / `JSON_ARRAY` / `JSON_OBJECT` / `JSON_INVALID` 这些常量；
下标越界不会崩，统一返回 `JSON_INVALID`。类型不对时 `json_as_*` 返回值类型的零值。

```aero
let doc = parse_json("{\"id\": 42, \"tags\": [\"a\", \"b\"]}");
if (json_ok(&doc)) {
    let id = json_get(&doc, json_root(&doc), "id");
    print("%lld\n", json_as_int(&doc, id));      // 42
    let tags = json_get(&doc, json_root(&doc), "tags");
    print("%lld\n", json_len(&doc, tags));       // 2
    print("%s\n", json_as_str(&doc, json_child(&doc, tags, 1)));  // b
}
```

支持的语法：`null` / `true` / `false` / 整数 / 浮点 / 字符串（含
`\" \\ \/ \b \f \n \r \t \uXXXX`）/ 数组 / 对象，键顺序按原文保留。不支持：
`\u` 代理对合并、注释、单引号、尾逗号。

`json_get_int` / `json_get_str` 是旧接口，签名没变，但内部改成先解析再取，
只认顶层成员（以前是全文扫 `"key": 数字`，内层同名 key 也会被扫出来）。
解析失败或不是数字/字符串时分别返回 `0` / `""`。

包自己的测试在 `core/aero-json/tests`：

```bash
cd core/aero-json/tests
aero run .
```

### aero-logger

```aero
fn log_error(msg: str) -> void
fn log_warn(msg: str) -> void
fn log_info(msg: str) -> void
fn log_debug(msg: str) -> void
fn log(level: str, msg: str) -> void
fn log_separator() -> void
fn log_kv(key: str, value: str) -> void
fn log_section(title: str) -> void
```

### aero-net（TCP 客户端）

```aero
struct TcpSocket

fn net_init() -> i32
fn net_cleanup() -> void
fn tcp_create() -> TcpSocket
fn tcp_connect(sock: &TcpSocket, ip: str, port: i32) -> i32
fn tcp_send(sock: &TcpSocket, data: str) -> i32
fn tcp_recv(sock: &TcpSocket, bufsize: i64) -> str
fn tcp_last_error() -> i32
fn tcp_close(sock: &TcpSocket) -> void
```

**只有客户端能力**：本包未提供 `bind` / `listen` / `accept`，无法直接做 TCP 服务端。

`tcp_connect` 的 `ip` 是点分十进制字符串，不做 DNS。连上返回 0，失败返回
错误码（Linux 是 errno，Windows 是 WSA 的错误码），同一份错误码也能用
`tcp_last_error()` 再取一次。`tcp_send` 返回真正写出去的字节数，出错返回 -1，
Linux 下带了 `MSG_NOSIGNAL`，连接断了只会拿到 -1 而不是进程被 SIGPIPE 干掉。
`tcp_recv` 一次最多收 `bufsize` 字节，对端关连接和出错都返回空串，要区分就紧接着
看 `tcp_last_error()`。

Linux / macOS 走 POSIX socket，不需要 `[link] libs`；Windows 走 Winsock，实现在
包的 `src/lib.windows.aero`。语言还没有条件编译，所以按文件名区分：目标含
`windows` 时包管理器取 `src/lib.<os>.aero`，否则取 `src/lib.aero`；链接参数同理，
`Aero.toml` 里的 `[link.windows].libs = ["ws2_32"]` 只在 Windows 目标下生效，
其余目标读 `[link.unix]`。两个文件的接口和行为保持一致。

### aero-regex（POSIX regex FFI，1.2.0）

> Windows 暂不支持：MinGW 没有 POSIX 的 `regcomp` / `regexec` / `regfree`，
> 这个包在 Windows 上链接会失败，`cargo test` 里对应的用例会跳过并打印原因。
> 1.2.8 再补 Windows 实现，别把它当成可用功能。

底层是 libc 的 `regcomp` / `regexec` / `regfree`，用 POSIX 扩展正则，
所以 `. * + ? [ ] ^ $ | {m,n}` 都能用。`\d` / `\w` / `\s` 会在编译前翻成
`[[:digit:]]` / `[[:alnum:]_]` / `[[:space:]]`，写在 `[...]` 里也能翻。

```aero
struct Regex
struct RegexMatch
struct RegexGroups

fn regex_compile(pattern: str) -> Regex
fn regex_compile_icase(pattern: str) -> Regex
fn regex_compile_flags(pattern: str, cflags: i32) -> Regex

fn regex_is_match(re: &Regex, text: str) -> bool
fn regex_find(re: &Regex, text: str) -> RegexMatch
fn regex_find_groups(re: &Regex, text: str) -> RegexGroups
fn regex_free(re: &Regex) -> void
fn regex_test(pattern: str, text: str) -> bool
fn regex_group(text: str, m: RegexMatch) -> str

fn regex_groups_matched(g: &RegexGroups) -> bool
fn regex_group_count(g: &RegexGroups) -> i64
fn regex_group_start(g: &RegexGroups, i: i64) -> i64
fn regex_group_end(g: &RegexGroups, i: i64) -> i64
fn regex_group_text(text: str, g: &RegexGroups, i: i64) -> str
```

分组方面以前 `nmatch=1`，只能拿到整体匹配；现在最多抓 10 组，第 0 组是整体。
没参与匹配的组，`regex_group_start` 返回 `-1`，`regex_group_text` 返回空串。
`regex_group_count` 是有效下标的边界（最大的已匹配下标 + 1），按它循环就行。

```aero
let re = regex_compile("(\\d+)-(\\d+)");
let g = regex_find_groups(&re, "on 2024-12 ok");
print("%lld 组\n", regex_group_count(&g));            // 3
print("%s\n", regex_group_text("on 2024-12 ok", &g, 1)); // 2024
regex_free(&re);
```

几个要注意的点：

- 编译失败会打印一行 `regex compile error: ...`，之后 `Regex.valid` 是 `false`，
  所有匹配函数都返回 false / 空，`regex_free` 是空操作。
- 用的是 POSIX ERE：不支持 `(?:...)`、懒惰量词 `*?`、反向引用 `\1`、前后瞻。
- `regex_t` 按 64 字节处理（glibc 的 x86_64 / aarch64 都是这个大小）。
- 依赖 libc 自带的 regex，Linux / macOS 直接能用，不需要 `[link] libs`。
  Windows 的 CRT 没有 `regcomp`，这个包在 Windows 上跑不起来。

包自己的测试在 `core/aero-regex/tests`：

```bash
cd core/aero-regex/tests
aero run .
```

### aero-test

```aero
fn assert_true(cond: bool, msg: str) -> void
fn assert_eq_i64(got: i64, expected: i64, msg: str) -> void
fn assert_eq_i32(got: i32, expected: i32, msg: str) -> void
fn assert_eq_str(got: str, expected: str, msg: str) -> void
fn test_group(name: str) -> void
fn test_summary(passed: i64, failed: i64) -> void
```

### aero-time

```aero
fn format_timestamp(secs: i64) -> str
fn format_duration(secs: i64) -> str
fn format_bytes(bytes: i64) -> str
fn timestamp() -> str
```

### aero-toml（1.2.0）

`parse_toml` 现在会解释 `[section]`，而且值带类型：字符串（转义解掉）、整数、
浮点、布尔、数组。结果是一张扁平条目表，每条是 `(section, key, value, kind)`，
顶层条目的 `section` 是空串。

```aero
struct TomlDoc
struct TomlEntry
struct TomlValue

fn parse_toml(s: str) -> TomlDoc

fn toml_ok(d: &TomlDoc) -> bool
fn toml_len(d: &TomlDoc) -> i64
fn toml_section(d: &TomlDoc, i: i64) -> str
fn toml_key(d: &TomlDoc, i: i64) -> str
fn toml_value(d: &TomlDoc, i: i64) -> str
fn toml_kind(d: &TomlDoc, i: i64) -> i64

fn toml_get(d: &TomlDoc, section: str, key: str) -> str
fn toml_get_any(d: &TomlDoc, key: str) -> str
fn toml_has(d: &TomlDoc, section: str, key: str) -> bool
fn toml_get_int(d: &TomlDoc, section: str, key: str) -> i64
fn toml_get_float(d: &TomlDoc, section: str, key: str) -> f64
fn toml_get_bool(d: &TomlDoc, section: str, key: str) -> bool

fn toml_array_len(s: str) -> i64
fn toml_array_at(s: str, idx: i64) -> str
fn toml_array_str(s: str, idx: i64) -> str

fn toml_value_kind(raw: str) -> i64
fn toml_value_str(raw: str) -> str

fn toml_parse_line(line: str) -> TomlValue
fn toml_is_section(line: str) -> bool
fn toml_is_comment(line: str) -> bool
```

`toml_kind` / `toml_value_kind` 返回 `TOML_STRING` / `TOML_INT` / `TOML_FLOAT` /
`TOML_BOOL` / `TOML_ARRAY` / `TOML_UNKNOWN`。缺的键分别返回 `""` / `0` / `false`。
`toml_get_any` 不看分段，按 key 找第一条。

```aero
let d = parse_toml(read_file("Cargo.toml"));
print("%s\n", toml_get(&d, "package", "name"));
print("%s\n", toml_get(&d, "package", "version"));
let ports = toml_get(&d, "server", "ports");
print("%lld 个端口\n", toml_array_len(ports));
print("%s\n", toml_array_str(ports, 0));
```

支持的语法：

- 基本字符串 `"..."`，转义认 `\" \\ \n \t \r \b \f \uXXXX`；字面量字符串 `'...'` 不转义。
- 整数可带 `+` / `-` 和下划线，浮点认小数点和指数。
- `true` / `false`、单层数组、行内 `#` 注释。
- `[a.b]` 分段名原样保留；`[[items]]` 按同名分段处理，重复的段会出多条同 section 的条目。
- 带引号的键（`"a key" = 1`）会被解掉引号。

不支持，遇到就当普通文本或坏行：多行字符串、跨行数组、嵌套数组、内联表 `{ }`、
日期时间。一行里既没有 `=` 也不是注释/分段时，`toml_ok` 记 `false`，但已经解出来的
条目仍然保留。

`toml_parse_line` / `toml_is_section` / `toml_is_comment` 签名没变，`toml_parse_line`
现在也会解字符串转义，三个函数都先跳过行首空白。

包自己的测试在 `core/aero-toml/tests`：

```bash
cd core/aero-toml/tests
aero run .
```

---

## 4. 语法要点

| 特性 | 写法 |
|---|---|
| 变量 | `let x: i64 = 1;` / `let mut y = 2;` |
| 函数 | `fn f(a: i64) -> i64 { a + 1 }`；块尾不带 `;` 的表达式就是返回值 |
| 闭包 | `|x: i64| -> i64 { x * x }`（参数和返回类型都必须标注） |
| 逻辑运算 | `&&` / `\|\|` / `!`（`!` 仅用于 `bool`） |
| 按位取反 | `~x`（仅用于整数）；`&` / `\|` / `^` / `<<` / `>>` |
| 无返回值函数 | `fn f() -> void { ... }`，`void` 与省略返回类型等价 |
| match | `match (v) { 0 => { .. } n => { .. } }`；裸标识符小写开头是绑定模式（`n`），大写开头是枚举变体 |
| 结构体 | `struct S { a: i64 }`，`S { a: 1 }` |
| 枚举 | `enum E { A, B(i64) }`，`E::B(3)` |
| trait | `trait T { fn m(this: Self) -> i64; }` + `impl T for S { fn m(this: S) -> i64 { ... } }`（`Self` 只能出现在 trait 声明里，impl 里写具体类型） |
| 泛型 | `fn max<T>(a: T, b: T) -> T`、`struct V<T> { ... }` |
| 模块 | `mod m { ... }` → 调用 `m::f()`；`use m::f;` |
| FFI | `extern "C" fn puts(s: str) -> i32;` |
| 属性 | `#[export]` / `#[no_mangle]` / `#[py_export]` |

---

## 5. 已知限制（1.2.6）

1. **闭包不能捕获外部变量**。捕获外部变量会在编译期直接报错：
   `closures cannot capture outer-scope variables (not yet supported)`。需要用的值请通过参数传进去。
2. **`mod` 的 `from "path"` 导入形式不存在**。仅有内联 `mod m { ... }`；文件模块会被拒绝。
3. **数值转换**只有 `int_to_f64`；没有 `f64_to_int`、`i32_to_i64` 等显式转换内置（整数窄化/扩展在赋值处由类型检查约束）。
4. **无服务端网络原语**：`aero-net` 只有 connect/send/recv。
5. **`String` / `Vec<T>` 的方法集**未在本文件逐一列出；常用方法见 `examples/` 与标准库包源码。
6. **闭包必须标注返回类型**。`|x: i64| x * x` 会报 `closure body returns a value but the closure has no return type; annotate it, ...`（编译器不从闭包体推断返回类型）。
7. **`let` 不支持元组解构，元组也没有 `t.0` 写法**。`let (a, b) = t;` 和 `t.0` 都会报解析错误；请写 `let t = ...;` 再用 `t[0]` / `t[1]` 取值。
8. **类型注解里没有函数指针类型**。`(i64) -> i64` 这种写法会报明确的解析错误；请声明具名 `fn` 并按名字传参（`let f = my_fn; f(x)` 可用）。
9. **数组下标只对常量做静态检查**。`a[5]`（长度 3）是编译错误；运行期下标不做边界检查，越界读取是未定义行为（与 C 一致）。
10. **整数除零/取模零运行期终止**。生成代码会打印 `aero: division by zero (line N)` 并 `abort()`（退出码 3），不再静默返回 0。
11. **整数溢出按二补数回绕**（与 Rust release 一致），不产生诊断。
12. **`match` 是语句，不是表达式**。arm 的块尾值会被丢弃，需要产出值请写 `return` 或赋值。
13. **非 `void` 函数必须每条路径都能返回**。函数体末尾必须 `return` 或是一个尾部表达式；
    每个分支都要覆盖，`if (x > 0) { return 1; }` 这种漏掉 `else` 的写法会报
    `function ... a path through its body reaches the end without returning a value`（1.2.6 之前静默返回 0）。
    `loop { ... }` 内没有 `break`、或 `match` 的所有 arm 都返回并且覆盖了全部变体（或含 `_` / 绑定兜底 arm），才视为不会落到末尾。
14. **`if` / `while` 的条件必须带括号**：`if (cond) { ... }`；`if` 也不是表达式，不能写 `let x = if ...`。
15. **同一作用域内不能重复 `let` 同名变量（没有 shadowing）**：会报 `variable ... is already declared in this scope`；换名或放进内层块。
16. **`match` 不做穷尽性检查**：运行时没有 arm 匹配就直接落在 `match` 之后；非 `void` 函数请补兜底 arm 或末尾 `return`。
