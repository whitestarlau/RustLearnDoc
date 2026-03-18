// ============================================================
// 第2章 §2.4：内存安全保证
// 文档章节：2.4
// ============================================================
// 运行方式：cargo run --bin ch02_memory_safety

use std::thread;

fn main() {
    println!("=== 第2章 §2.4：内存安全保证 ===\n");

    demo_option_nullptr();
    demo_array_bounds();
    demo_lifecycle_check();
}

// ------------------------------------------------------------
// 示例1：Option<T> 消除空指针异常
// 对比 Java/Kotlin/Swift/C# 的可选类型
// ------------------------------------------------------------
fn demo_option_nullptr() {
    println!("--- 示例1：Option<T> 消除空指针 ---");

    // 模拟可能返回空值的函数
    fn get_user(id: u32) -> Option<String> {
        if id == 1 {
            Some("Alice".to_string())
        } else {
            None
        }
    }

    let user = get_user(1);
    let missing = get_user(999);

    // 方式1：模式匹配（最安全）
    match &user {
        Some(name) => println!("找到用户: {}", name),
        None => println!("用户不存在"),
    }

    // 方式2：map_or 提供默认值
    let len = missing.map_or(0, |s| s.len());
    println!("用户名长度（不存在时为0）: {}", len);

    // 方式3：is_some/is_none 检查
    if user.is_some() {
        println!("user 存在");
    }

    // 方式4：? 操作符传播 None
    fn process() -> Option<usize> {
        let name = get_user(1)?; // 如果是 None，直接返回
        Some(name.len())
    }
    println!("处理结果: {:?}", process());

    println!("✅ Option<T> 强制处理 None 情况，编译时消除空指针异常\n");
}

// ------------------------------------------------------------
// 示例2：数组边界检查
// 对比 C/C++ 的缓冲区溢出
// ------------------------------------------------------------
fn demo_array_bounds() {
    println!("--- 示例2：数组边界检查 ---");

    let arr = [1, 2, 3, 4, 5];

    // 安全的索引访问（运行时检查）
    match arr.get(2) {
        Some(value) => println!("arr[2] = {}", value),
        None => println!("索引越界"),
    }

    match arr.get(10) {
        Some(value) => println!("arr[10] = {}", value),
        None => println!("arr[10] 越界，返回 None"),
    }

    // 编译时已知范围：使用 for 循环
    for (i, v) in arr.iter().enumerate() {
        println!("arr[{}] = {}", i, v);
    }

    println!("✅ 边界检查防止缓冲区溢出，Rust 在安全和性能间取得平衡\n");
}

// ------------------------------------------------------------
// 示例3：生命周期检查
// 编译时确保引用始终有效
// ------------------------------------------------------------
fn demo_lifecycle_check() {
    println!("--- 示例3：生命周期检查 ---");

    // ❌ 编译错误示例（已注释）：
    // fn get_dangling() -> &String {
    //     let s = String::from("hello");
    //     &s  // 错误！s 将被释放，返回悬垂引用
    // }

    // ✅ 正确：返回所有权
    fn get_string() -> String {
        String::from("hello")
    }

    // ✅ 正确：返回静态生命周期
    fn get_static() -> &'static str {
        "hello"
    }

    let owned = get_string();
    let static_str = get_static();

    println!("owned = {}", owned);
    println!("static = {}", static_str);

    println!("✅ 编译器阻止悬垂引用，确保引用始终有效\n");
}

// ------------------------------------------------------------
// 示例4：数据竞争检测（编译时）
// ------------------------------------------------------------
fn demo_data_race_check() {
    println!("--- 示例4：数据竞争检测 ---");

    let mut data = vec![1, 2, 3];

    // ❌ 编译错误：可能的数据竞争
    // thread::spawn(|| {
    //     data.push(4);  // 错误！可变引用可能与主线程冲突
    // });

    // ✅ 正确：move 闭包转移所有权
    let handle = thread::spawn(move || {
        let mut local = data; // data 的所有权移入线程
        local.push(4);
        local
    });

    let result = handle.join().unwrap();
    println!("线程内修改: {:?}", result);

    println!("✅ Rust 在编译期检测数据竞争，无需运行时检查\n");
}
