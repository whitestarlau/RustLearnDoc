// ============================================================
// 第1章：零成本抽象 (Zero-Cost Abstractions)
// 文档章节：1.2
// ============================================================
// 运行方式：cargo run --bin ch01_zero_cost

use std::time::Instant;

fn main() {
    println!("=== 第1章：零成本抽象 ===\n");

    demo_iterator_vs_loop();
    demo_lazy_evaluation();
}

// ------------------------------------------------------------
// 示例1：迭代器 vs 手动循环
// 两种写法的结果完全相同，编译后性能几乎一致
// ------------------------------------------------------------
fn demo_iterator_vs_loop() {
    println!("--- 示例1：迭代器 vs 手动循环 ---");

    // 高级抽象：迭代器（惰性求值，零内存分配）
    let t1 = Instant::now();
    let sum_iter: i32 = (1..=1000).filter(|x| x % 2 == 0).map(|x| x * 2).sum();
    let d1 = t1.elapsed();

    // 底层实现：手动循环
    let t2 = Instant::now();
    let mut sum_loop = 0i32;
    for x in 1..=1000 {
        if x % 2 == 0 {
            sum_loop += x * 2;
        }
    }
    let d2 = t2.elapsed();

    println!("迭代器结果: {}  耗时: {:?}", sum_iter, d1);
    println!("手动循环结果: {}  耗时: {:?}", sum_loop, d2);
    assert_eq!(sum_iter, sum_loop, "两种方式结果必须相同");
    println!("✅ 两种写法结果完全一致，迭代器版本更易读、更安全\n");
}

// ------------------------------------------------------------
// 示例2：惰性求值——链式迭代器不产生中间集合
// 对比 Kotlin 的 list.filter{}.map{} 会创建中间集合
// ------------------------------------------------------------
#[derive(Debug)]
struct Item {
    name: String,
    is_active: bool,
    value: i32,
}

impl Item {
    fn to_ui_model(&self) -> String {
        format!("[UI] {} = {}", self.name, self.value)
    }
}

fn update_ui(model: String) {
    println!("  更新UI: {}", model);
}

fn demo_lazy_evaluation() {
    println!("--- 示例2：惰性求值（对比 Kotlin 中间集合问题）---");

    let list = vec![
        Item {
            name: "A".into(),
            is_active: true,
            value: 10,
        },
        Item {
            name: "B".into(),
            is_active: false,
            value: 20,
        },
        Item {
            name: "C".into(),
            is_active: true,
            value: 30,
        },
        Item {
            name: "D".into(),
            is_active: false,
            value: 40,
        },
    ];

    // Rust：惰性求值，零内存分配，无中间集合
    println!("激活项目的UI更新（惰性迭代器，无中间集合）:");
    list.iter()
        .filter(|x| x.is_active)
        .map(|x| x.to_ui_model())
        .for_each(|x| update_ui(x));

    println!("✅ 整个链式调用只遍历一次，无中间集合，对比 Kotlin 的 GC 压力\n");
}
