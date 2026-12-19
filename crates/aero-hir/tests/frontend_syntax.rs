//! 1.2.7 语法 B 级的集成测试：从源码一路走词法、语法、降级到类型推断，
//! 覆盖 if / while / for 条件括号可选和 `elif` 别名，确认老写法没被顶掉。

use aero_hir::hir::HirStmt;
use aero_hir::{lower_and_check, HircError, HirProgram};
use aero_parse::parse_source;

/// 整条前端跑一遍，解析不过就直接 panic（这属于测试本身写错）
fn frontend(src: &str) -> HirProgram {
    let ast = parse_source(src)
        .unwrap_or_else(|e| panic!("解析失败: {} ({}:{})", e.msg, e.line, e.col));
    match lower_and_check(&ast) {
        Ok((hir, _)) => hir,
        Err(e) => panic!("前端报错: {} ({}:{})", e.msg(), e.line(), e.col()),
    }
}

/// 期待前端报错，返回错误信息
fn frontend_err(src: &str) -> String {
    let ast = parse_source(src)
        .unwrap_or_else(|e| panic!("解析失败: {} ({}:{})", e.msg, e.line, e.col));
    match lower_and_check(&ast) {
        Ok(_) => panic!("应该报错，结果过了: {src}"),
        Err(e) => format!("{} ({}:{})", e.msg(), e.line(), e.col()),
    }
}

/// 数一数 `elif` 链条有多长（每层 `else` 里套一个 `if`）
fn if_chain_depth(stmt: &HirStmt) -> usize {
    let mut depth = 0;
    let mut cur = stmt;
    loop {
        match cur {
            HirStmt::If { else_body, .. } => {
                depth += 1;
                match else_body.stmts.as_slice() {
                    [next @ HirStmt::If { .. }] => cur = next,
                    _ => break,
                }
            }
            _ => break,
        }
    }
    depth
}

#[test]
fn elif_chain_lowers_to_nested_if() {
    let src = r#"
let x = 2;
if x == 1 { print(1); } elif x == 2 { print(2); } elif x == 3 { print(3); } else { print(4); }
"#;
    let hir = frontend(src);
    assert_eq!(if_chain_depth(&hir.main.stmts[1]), 3, "三个分支加一个 else");
}

#[test]
fn else_if_chain_still_works() {
    // 老写法 `else if` 继续能用，和 `elif` 是同一棵树
    let src = r#"
let x = 2;
if x == 1 { print(1); } else if x == 2 { print(2); } else { print(3); }
"#;
    let hir = frontend(src);
    assert_eq!(if_chain_depth(&hir.main.stmts[1]), 2);
}

#[test]
fn bare_conditions_lower_and_typecheck() {
    let src = r#"
let i = 0;
while i < 3 { i = i + 1; }
for x in [1, 2, 3] { print(x); }
if i > 0 { print(i); }
"#;
    let hir = frontend(src);
    assert!(matches!(hir.main.stmts[1], HirStmt::While { .. }));
    assert!(matches!(hir.main.stmts[2], HirStmt::For { .. }));
    assert!(matches!(hir.main.stmts[3], HirStmt::If { .. }));
}

#[test]
fn parenthesized_conditions_still_typecheck() {
    // 括号老写法，行为和过去一致
    let src = r#"
let i = 0;
while (i < 3) { i = i + 1; }
for (x in [1, 2, 3]) { print(x); }
if (i > 0) { print(i); } else { print(0); }
"#;
    let hir = frontend(src);
    assert!(matches!(hir.main.stmts[1], HirStmt::While { .. }));
    assert!(matches!(hir.main.stmts[2], HirStmt::For { .. }));
    assert!(matches!(hir.main.stmts[3], HirStmt::If { .. }));
}

#[test]
fn nested_conditions_mixed_parens() {
    let src = r#"
let n = 3;
let total = 0;
while n > 0 {
    if (n == 1) { total = total + 1; } elif n == 2 { total = total + 2; } else { total = total + 3; }
    n = n - 1;
}
for x in [1, 2] { if x > 1 { print(x); } }
print(total);
"#;
    let hir = frontend(src);
    match &hir.main.stmts[2] {
        HirStmt::While { body, .. } => {
            assert_eq!(if_chain_depth(&body.stmts[0]), 2);
            assert!(matches!(body.stmts[1], HirStmt::Assign { .. }));
        }
        other => panic!("期望 while，拿到 {other:?}"),
    }
    match &hir.main.stmts[3] {
        HirStmt::For { body, .. } => {
            assert!(matches!(body.stmts[0], HirStmt::If { .. }));
        }
        other => panic!("期望 for，拿到 {other:?}"),
    }
}

#[test]
fn bare_condition_is_still_checked_for_bool() {
    // 括号省掉了，但类型检查一点没松
    assert!(frontend_err("if 1 { print(1); }").contains("boolean"));
    assert!(frontend_err("let i = 0; while i { i = i + 1; }").contains("boolean"));
    assert!(
        frontend_err("if true { print(1); } elif 1 { print(2); }").contains("boolean"),
        "elif 的条件也要查类型"
    );
}

#[test]
fn struct_literal_in_condition_needs_parens() {
    // 不带括号时 `名字 {` 是语句块；要写结构体字面量就加括号
    let src = r#"
struct P { x: i64 }
let p = P { x: 1 };
if (P { x: 2 }).x > 0 { print(p.x); }
"#;
    let hir = frontend(src);
    // 顶层 struct 定义不进 main 语句表，第 0 条是 let，第 1 条是 if
    assert!(matches!(hir.main.stmts[1], HirStmt::If { .. }));
}

#[test]
fn fn_body_with_elif_and_bare_conditions() {
    let src = r#"
fn classify(n: i64) -> i64 {
    if n < 0 { return 0; } elif n == 0 { return 1; } else { return 2; }
}
print(classify(-1));
"#;
    let hir = frontend(src);
    let f = hir
        .funcs
        .iter()
        .find(|f| f.name == "classify")
        .expect("没找到 classify");
    assert_eq!(if_chain_depth(&f.body.stmts[0]), 2);
}
