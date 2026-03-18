// ============================================================
// 第3章：错误处理机制
// 文档章节：3.1 - 3.3
// ============================================================
// 运行方式：cargo run --bin ch03_error_handling

use std::fs::File;
use std::io::{self, Read, Write};
use std::num::ParseIntError;

fn main() {
    println!("=== 第3章：错误处理机制 ===\n");

    demo_result_type();
    demo_option_vs_null();
    demo_error_propagation();
    demo_panic_vs_recover();
}

// ------------------------------------------------------------
// 示例1：Result<T, E> 类型
// 对比 Java 的 try-catch
// ------------------------------------------------------------
fn demo_result_type() {
    println!("--- 示例1：Result<T, E> 类型 ---");

    // Result 枚举定义：
    // enum Result<T, E> { Ok(T), Err(E) }

    // 模拟可能失败的除法
    fn divide(a: f64, b: f64) -> Result<f64, String> {
        if b == 0.0 {
            Err("除数不能为0".to_string())
        } else {
            Ok(a / b)
        }
    }

    let result = divide(10.0, 2.0);
    match result {
        Ok(value) => println!("10 / 2 = {}", value),
        Err(e) => println!("错误: {}", e),
    }

    let result2 = divide(10.0, 0.0);
    match result2 {
        Ok(value) => println!("10 / 0 = {}", value),
        Err(e) => println!("错误: {}", e),
    }

    // 使用 unwrap 和 expect
    let ok_value = divide(20.0, 4.0).unwrap();
    println!("unwrap: 20 / 4 = {}", ok_value);

    // let err = divide(20.0, 0.0).expect("除法失败"); // panic

    println!("✅ Result<T, E> 让错误处理成为代码契约的一部分\n");
}

// ------------------------------------------------------------
// 示例2：Option<T> vs 空指针
// ------------------------------------------------------------
fn demo_option_vs_null() {
    println!("--- 示例2：Option<T> vs 空指针 ---");

    fn find_user(id: u32) -> Option<String> {
        if id == 1 {
            Some("Alice".to_string())
        } else {
            None
        }
    }

    let user = find_user(1);
    let missing = find_user(999);

    // 必须显式处理 None
    match user {
        Some(name) => println!("找到用户: {}", name),
        None => println!("用户不存在"),
    }

    // 使用 if let 简化
    if let Some(name) = missing {
        println!("找到: {}", name);
    } else {
        println!("用户不存在（使用 if let 处理）");
    }

    // unwrap_or 提供默认值
    let name = find_user(999).unwrap_or("匿名用户".to_string());
    println!("默认用户: {}", name);

    // ? 操作符传播 None
    fn get_user_name() -> Option<usize> {
        let name = find_user(1)?; // None 直接返回
        Some(name.len())
    }
    println!("名字长度: {:?}", get_user_name());

    println!("✅ Option<T> 强制处理缺失值，编译时消除 NullPointerException\n");
}

// ------------------------------------------------------------
// 示例3：? 操作符错误传播
// 对比传统 try-catch 的繁琐写法
// ------------------------------------------------------------
fn demo_error_propagation() {
    println!("--- 示例3：? 操作符错误传播 ---");

    // 不使用 ? 的繁琐写法
    fn read_file_old(path: &str) -> Result<String, io::Error> {
        let mut file = match File::open(path) {
            Ok(f) => f,
            Err(e) => return Err(e),
        };
        let mut contents = String::new();
        match file.read_to_string(&mut contents) {
            Ok(_) => Ok(contents),
            Err(e) => Err(e),
        }
    }

    // 使用 ? 的简洁写法
    fn read_file_new(path: &str) -> Result<String, io::Error> {
        let mut file = File::open(path)?; // 失败直接返回 Err
        let mut contents = String::new();
        file.read_to_string(&mut contents)?; // 失败直接返回 Err
        Ok(contents)
    }

    // 实际测试：创建临时文件
    let path = "/tmp/test_rust.txt";
    std::fs::write(path, "Hello, Rust!").unwrap();

    match read_file_new(path) {
        Ok(contents) => println!("文件内容: {}", contents.trim()),
        Err(e) => println!("读取失败: {}", e),
    }

    // 清理
    std::fs::remove_file(path).ok();

    println!("✅ ? 操作符让错误传播像异常一样简洁，但更显式、更安全\n");
}

// ------------------------------------------------------------
// 示例4：panic vs 可恢复错误
// ------------------------------------------------------------
fn demo_panic_vs_recover() {
    println!("--- 示例4：panic vs 可恢复错误 ---");

    // 不可恢复错误：使用 panic!
    // let v = vec![1, 2, 3];
    // v.get(100).unwrap();  // panic

    // 可恢复错误：使用 Result
    let v = vec![1, 2, 3];
    match v.get(100) {
        Some(value) => println!("{}", value),
        None => println!("索引越界，但这是可预期的错误"),
    }

    // 区别：
    // - panic: 用于"绝对不应该发生"的错误（如 bug）
    // - Result: 用于"可能发生"的错误（如文件不存在）

    println!("✅ panic 用于不可恢复错误，Result 用于可恢复错误\n");
}
