// ============================================================
// 第2章 §2.0：内存布局基础（栈、堆、常量区）
// 文档章节：2.0
// ============================================================
// 运行方式：cargo run --bin ch02_memory_layout

fn main() {
    println!("=== 第2章 §2.0：内存布局基础 ===\n");

    demo_stack();
    demo_heap();
    demo_static_const();
    demo_memory_sizes();
}

// ------------------------------------------------------------
// 示例1：栈内存
// 基本类型、固定大小数组、纯栈结构体 → 全部在栈上
// ------------------------------------------------------------
fn demo_stack() {
    println!("--- 示例1：栈内存 ---");

    let x: i32 = 42; // 4字节在栈上
    let y: f64 = 3.14; // 8字节在栈上
    let flag: bool = true; // 1字节在栈上
    let arr: [i32; 5] = [1, 2, 3, 4, 5]; // 20字节在栈上

    #[derive(Debug)]
    struct Point {
        x: i32,
        y: i32,
    }
    let p = Point { x: 10, y: 20 }; // 8字节在栈上

    println!("x = {} (i32, 栈上 {} 字节)", x, std::mem::size_of_val(&x));
    println!("y = {} (f64, 栈上 {} 字节)", y, std::mem::size_of_val(&y));
    println!(
        "flag = {} (bool, 栈上 {} 字节)",
        flag,
        std::mem::size_of_val(&flag)
    );
    println!(
        "arr = {:?} ([i32;5], 栈上 {} 字节)",
        arr,
        std::mem::size_of_val(&arr)
    );
    println!(
        "p = {:?} (Point, 栈上 {} 字节)",
        p,
        std::mem::size_of_val(&p)
    );
    println!("✅ 这些变量在函数结束时自动释放，无需任何手动操作\n");
}

// ------------------------------------------------------------
// 示例2：堆内存
// String / Vec / Box → 控制块在栈上，数据在堆上
// ------------------------------------------------------------
fn demo_heap() {
    println!("--- 示例2：堆内存 ---");

    let s = String::from("hello world");
    // 栈上：ptr(8) + len(8) + cap(8) = 24字节
    // 堆上：实际字符串数据
    println!("String \"{}\"", s);
    println!(
        "  栈上 String 结构体大小: {} 字节",
        std::mem::size_of::<String>()
    );
    println!("  堆上数据长度: {} 字节", s.len());

    let v = vec![1i32, 2, 3, 4, 5];
    println!("Vec<i32> {:?}", v);
    println!(
        "  栈上 Vec 结构体大小: {} 字节",
        std::mem::size_of::<Vec<i32>>()
    );
    println!(
        "  堆上元素占用: {} 字节",
        v.len() * std::mem::size_of::<i32>()
    );

    let boxed = Box::new(42i32);
    println!("Box<i32> = {}", boxed);
    println!(
        "  栈上 Box 指针大小: {} 字节",
        std::mem::size_of::<Box<i32>>()
    );
    println!("  堆上数据大小: {} 字节", std::mem::size_of::<i32>());

    println!("✅ 当 s / v / boxed 离开作用域，堆内存自动释放（所有权系统保证）\n");
}

// ------------------------------------------------------------
// 示例3：常量区（static / const / 字符串字面量）
// ------------------------------------------------------------

// 编译时常量（存储在二进制文件的数据段）
const MAX_POINTS: u32 = 100_000;

// 静态变量（也存储在数据段）
static mut COUNTER: u32 = 0;

fn demo_static_const() {
    println!("--- 示例3：常量区（static / const） ---");

    // 字符串字面量：存储在 .rodata 段，生命周期为 'static
    let static_str: &'static str = "Hello, World!";

    println!("MAX_POINTS = {} (const u32)", MAX_POINTS);
    println!("static_str = \"{}\" (&'static str)", static_str);

    // 访问 static mut 需要 unsafe
    unsafe {
        COUNTER += 1;
        println!("COUNTER = {} (static mut u32, 需要 unsafe 访问)", COUNTER);
    }

    println!("✅ const/static 在程序整个运行期间有效，无需分配/释放\n");
}

// ------------------------------------------------------------
// 示例4：各类型内存占用汇总
// ------------------------------------------------------------
fn demo_memory_sizes() {
    println!("--- 示例4：各类型内存大小对比 ---");

    println!("{:<20} {:>10}", "类型", "栈上大小(字节)");
    println!("{}", "-".repeat(32));
    println!("{:<20} {:>10}", "bool", std::mem::size_of::<bool>());
    println!("{:<20} {:>10}", "char", std::mem::size_of::<char>());
    println!("{:<20} {:>10}", "i32", std::mem::size_of::<i32>());
    println!("{:<20} {:>10}", "i64", std::mem::size_of::<i64>());
    println!("{:<20} {:>10}", "f64", std::mem::size_of::<f64>());
    println!("{:<20} {:>10}", "usize", std::mem::size_of::<usize>());
    println!("{:<20} {:>10}", "&str", std::mem::size_of::<&str>()); // fat pointer
    println!("{:<20} {:>10}", "String", std::mem::size_of::<String>());
    println!("{:<20} {:>10}", "Vec<i32>", std::mem::size_of::<Vec<i32>>());
    println!("{:<20} {:>10}", "Box<i32>", std::mem::size_of::<Box<i32>>());
    println!("{:<20} {:>10}", "[i32; 5]", std::mem::size_of::<[i32; 5]>());
    println!("✅ 注意 String/Vec 的栈上固定为 24 字节（ptr+len+cap），数据在堆上");
}
