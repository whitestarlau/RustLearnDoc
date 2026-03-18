// ============================================================
// 第2章 §2.1：所有权系统（Ownership）
// 文档章节：2.1
// ============================================================
// 运行方式：cargo run --bin ch02_ownership

fn main() {
    println!("=== 第2章 §2.1：所有权系统 ===\n");

    demo_ownership_rules();
    demo_move_vs_copy();
    demo_ownership_function();
    demo_concurrent_safety();
}

// ------------------------------------------------------------
// 示例1：所有权基本规则
// 规则1：每个值有唯一所有者
// 规则2：任意时刻只有一个所有者
// 规则3：所有者离开作用域时值自动释放
// ------------------------------------------------------------
fn demo_ownership_rules() {
    println!("--- 示例1：所有权基本规则 ---");

    // 字符串的所有权
    let s1 = String::from("hello"); // s1 是 "hello" 的所有者
    let s2 = s1; // 所有权从 s1 移动到 s2

    // println!("{}", s1);  // ❌ 编译错误！s1 不再拥有值
    println!("{}", s2); // ✅ s2 是当前所有者

    // s2 离开作用域，"hello" 被自动释放
    println!("✅ 所有权转移后，原变量失效，避免了 use-after-free\n");
}

// ------------------------------------------------------------
// 示例2：移动（Move）vs 拷贝（Copy）
// Copy 类型：位拷贝，原变量仍有效（基本类型）
// Move 类型：所有权转移，原变量失效（String/Vec等）
// ------------------------------------------------------------
fn demo_move_vs_copy() {
    println!("--- 示例2：移动 vs 拷贝 ---");

    // Copy 类型（栈上数据）
    let x = 5;
    let y = x; // 拷贝值，x 仍然有效
    println!("Copy 类型: x = {}, y = {}", x, y);
    println!("✅ i32 实现了 Copy trait，赋值时是拷贝而非移动");

    // Move 类型（堆上数据）
    let s1 = String::from("hello");
    let s2 = s1; // Move：s1 失效，s2 获得所有权
                 // println!("{}", s1);  // ❌ 编译错误：borrow of moved value
    println!("Move 类型: s2 = \"{}\"", s2);

    // 自定义 Copy 类型
    #[derive(Copy, Clone, Debug)]
    struct Point {
        x: i32,
        y: i32,
    }
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1; // 拷贝，p1 仍然有效
    println!("自定义 Copy: p1 = {:?}, p2 = {:?}", p1, p2);
    println!("✅ Point 派生 Copy，拷贝后原变量仍有效\n");
}

// ------------------------------------------------------------
// 示例3：函数调用中的所有权转移
// ------------------------------------------------------------
fn takes_ownership(s: String) {
    println!("  takes_ownership 收到: {}", s);
} // s 离开作用域，传入的字符串被释放

fn returns_ownership() -> String {
    String::from("created")
} // 返回值的所有权转移给调用者

fn demo_ownership_function() {
    println!("--- 示例3：函数调用中的所有权转移 ---");

    let s = String::from("hello");
    println!("调用前: s = \"{}\"", s);
    takes_ownership(s); // s 的所有权转移给函数
                        // println!("{}", s);  // ❌ 编译错误！s 已失效
    println!("✅ 函数调用后，原所有者失去所有权\n");

    let s1 = returns_ownership(); // 获得返回值的所有权
    let s2 = s1; // 所有权再次转移
    println!("返回所有权: s2 = \"{}\"", s2);
    println!("✅ 返回值自动转移所有权\n");
}

// ------------------------------------------------------------
// 示例4：并发安全——所有权防止数据竞争
// ------------------------------------------------------------
use std::thread;

fn demo_concurrent_safety() {
    println!("--- 示例4：并发安全（所有权 + move 闭包） ---");

    let data = vec![1, 2, 3, 4, 5];
    println!("原始数据: {:?}", data);

    // ❌ 编译错误：不能在线程间传递可变引用
    // thread::spawn(|| {
    //     data.push(6);  // 错误！可能的数据竞争
    // });

    // ✅ 正确：所有权转移给线程（每个线程拥有独立数据）
    let handle = thread::spawn(move || {
        let mut local_data = data; // data 的所有权移入闭包
        local_data.push(6);
        println!("  线程内数据: {:?}", local_data);
        local_data // 返回数据
    });

    let result = handle.join().unwrap();
    println!("线程返回数据: {:?}", result);
    println!("✅ 通过 move 转移所有权，编译时保证无数据竞争\n");
}
