// ============================================================
// 第2章 §2.2：借用与生命周期（Borrowing & Lifetimes）
// 文档章节：2.2
// ============================================================
// 运行方式：cargo run --bin ch02_borrowing

fn main() {
    println!("=== 第2章 §2.2：借用与生命周期 ===\n");

    demo_immutable_borrow();
    demo_mutable_borrow();
    demo_borrow_rules();
    demo_lifetime_struct();
}

// ------------------------------------------------------------
// 示例1：不可变引用 vs 可变引用
// ------------------------------------------------------------
fn demo_immutable_borrow() {
    println!("--- 示例1：不可变引用 ---");

    let mut s = String::from("hello");

    // 不可变借用：可以同时存在多个
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {}, r2 = {}", r1, r2);
    println!("✅ 多个不可变引用可以同时存在");

    // r1 和 r2 在这里仍然有效，可以继续使用
    println!("使用后: {} and {}", r1, r2);

    // 可变借用：必须在所有不可变借用结束后
    let r3 = &mut s;
    r3.push_str(", world");
    println!("r3 (可变) = {}", r3);

    // r1/r2/r3 在这里都失效了
    println!("s = {}", s);
    println!("\n");
}

// ------------------------------------------------------------
// 示例2：可变借用（必须没有其他引用同时存在）
// ------------------------------------------------------------
fn demo_mutable_borrow() {
    println!("--- 示例2：可变借用 ---");

    let mut s = String::from("hello");
    println!("原始: s = \"{}\"", s);

    // 正确：在作用域内依次使用
    {
        let r1 = &s;
        println!("  不可变借用: {}", r1);
    } // r1 作用域结束

    let r2 = &mut s;
    r2.push_str(", world");
    println!("  可变借用后: {}", r2);

    println!("最终: s = \"{}\"", s);
    println!("✅ 可变借用必须在所有不可变借用结束后才能使用\n");
}

// ------------------------------------------------------------
// 示例3：借用规则（编译时强制检查）
// ------------------------------------------------------------
fn demo_borrow_rules() {
    println!("--- 示例3：借用规则 ---");

    // ❌ 错误示例：同时存在可变和不可变引用
    // let mut s = String::from("hello");
    // let r1 = &s;
    // let r2 = &mut s;  // 编译错误！
    // println!("{}, {}", r1, r2);

    println!("编译时检查防止以下问题:");
    println!("  1. 数据竞争（多个可变引用同时访问）");
    println!("  2. 悬垂引用（引用已释放的内存）");
    println!("  3. 同时存在可变和不可变引用");
    println!("✅ Rust 编译器在编译期就消除这些 bug\n");
}

// ------------------------------------------------------------
// 示例4：结构体中的生命周期标注
// ------------------------------------------------------------

// 生命周期 'a 表示 name/email 必须和 user 活得一样久
struct User<'a> {
    name: &'a str,
    email: &'a str,
}

fn demo_lifetime_struct() {
    println!("--- 示例4：结构体中的生命周期 ---");

    let name = String::from("Alice");
    let email = String::from("alice@example.com");

    // user 借用了 name 和 email
    let user = User {
        name: &name,
        email: &email,
    };

    println!("User: {} <{}>", user.name, user.email);
    println!("✅ 生命周期标注确保引用始终有效\n");
}

// 函数参数借用（不需要显式生命周期，因为编译器可以推断）
fn calculate_length(s: &String) -> usize {
    s.len()
}

fn add_world(s: &mut String) {
    s.push_str(", world");
}

// 返回引用需要显式生命周期
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn demo_borrowing_functions() {
    println!("--- 示例5：函数中的借用 ---");

    let mut s = String::from("hello");

    let len = calculate_length(&s);
    println!("长度: {} of '{}'", len, s);

    add_world(&mut s);
    println!("修改后: {}", s);

    let s1 = "short";
    let s2 = "longer string";
    let result = longest(s1, s2);
    println!("更长的: {}", result);
}
