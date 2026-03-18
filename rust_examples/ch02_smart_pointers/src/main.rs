// ============================================================
// 第2章 §2.3：智能指针（Smart Pointers）
// 文档章节：2.3
// ============================================================
// 运行方式：cargo run --bin ch02_smart_pointers

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::thread;

fn main() {
    println!("=== 第2章 §2.3：智能指针 ===\n");

    demo_rc();
    demo_arc();
    demo_weak();
    demo_box();
    demo_refcell();
}

// ------------------------------------------------------------
// 示例1：Rc<T> - 引用计数（单线程）
// 解决：一个值需要多个所有者
// ------------------------------------------------------------
fn demo_rc() {
    println!("--- 示例1：Rc<T> 引用计数（单线程） ---");

    // 场景：多个 UI 组件共享同一份数据
    struct UIState {
        text: String,
        count: i32,
    }

    // 创建共享数据
    let state = Rc::new(UIState {
        text: "Hello".to_string(),
        count: 0,
    });

    // 克隆引用（不拷贝数据，只是增加计数）
    let label1 = Rc::clone(&state);
    let label2 = Rc::clone(&state);
    let button = Rc::clone(&state);

    println!("Label1: {}", label1.text);
    println!("Label2: {}", label2.text);
    println!("Button: {}", button.text);

    println!("引用计数: {}", Rc::strong_count(&state)); // 4

    // 引用离开作用域，计数减少
    drop(label1);
    println!("drop(label1) 后计数: {}", Rc::strong_count(&state)); // 3

    println!("✅ Rc 允许多个所有者，通过引用计数管理生命周期（仅单线程）\n");
}

// ------------------------------------------------------------
// 示例2：Arc<T> - 原子引用计数（多线程）
// 解决：多线程间共享数据
// ------------------------------------------------------------
fn demo_arc() {
    println!("--- 示例2：Arc<T> 原子引用计数（多线程） ---");

    struct GameState {
        player_count: usize,
        score: u64,
    }

    let state = Arc::new(GameState {
        player_count: 4,
        score: 1000,
    });

    let mut handles = vec![];

    for i in 0..4 {
        let state_clone = Arc::clone(&state);
        let handle = thread::spawn(move || {
            println!(
                "  线程 {}: Players={}, Score={}",
                i, state_clone.player_count, state_clone.score
            );
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("✅ Arc 是线程安全的 Rc，用于多线程间共享数据\n");
}

// ------------------------------------------------------------
// 示例3：Weak<T> - 弱引用（打破循环引用）
// ------------------------------------------------------------
fn demo_weak() {
    println!("--- 示例3：Weak<T> 弱引用 ---");

    // 场景：父子节点关系（类似 UI 树）
    struct Node {
        value: i32,
        children: Vec<Rc<RefCell<Node>>>,
        parent: Option<Weak<RefCell<Node>>>, // 父节点用弱引用
    }

    impl Node {
        fn new(value: i32) -> Rc<RefCell<Self>> {
            Rc::new(RefCell::new(Node {
                value,
                children: Vec::new(),
                parent: None,
            }))
        }

        fn add_child(parent: &Rc<RefCell<Node>>, child: Rc<RefCell<Node>>) {
            child.borrow_mut().parent = Some(Rc::downgrade(parent));
            parent.borrow_mut().children.push(child);
        }
    }

    let parent = Node::new(1);
    let child = Node::new(2);

    Node::add_child(&parent, Rc::clone(&child));

    // 通过弱引用访问父节点
    if let Some(weak_parent) = &child.borrow().parent {
        if let Some(strong_parent) = weak_parent.upgrade() {
            println!("子节点的父节点值: {}", strong_parent.borrow().value);
        }
    }

    println!("✅ 使用 Weak 避免循环引用导致的内存泄漏\n");
}

// ------------------------------------------------------------
// 示例4：Box<T> - 明确堆分配
// ------------------------------------------------------------
fn demo_box() {
    println!("--- 示例4：Box<T> 明确堆分配 ---");

    struct Transform {
        position: (f32, f32, f32),
        rotation: f32,
    }

    struct GameObject {
        name: String,
        transform: Box<Transform>,
        mesh_data: Box<[u8]>,
    }

    let player = GameObject {
        name: "Player".to_string(),
        transform: Box::new(Transform {
            position: (0.0, 0.0, 0.0),
            rotation: 0.0,
        }),
        mesh_data: Box::new([0u8; 1024]), // 1KB mesh 数据
    };

    println!("Player: {}", player.name);
    println!("Position: {:?}", player.transform.position);
    println!(
        "Box 栈上大小: {} 字节",
        std::mem::size_of::<Box<Transform>>()
    );
    println!("✅ Box 明确数据在堆上，适用于递归类型和特征对象\n");
}

// ------------------------------------------------------------
// 示例5：RefCell<T> - 内部可变性
// 配合 Rc 实现可变的共享数据
// ------------------------------------------------------------
fn demo_refcell() {
    println!("--- 示例5：RefCell<T> 内部可变性 ---");

    let data = Rc::new(RefCell::new(vec![1, 2, 3]));
    println!("原始: {:?}", data.borrow());

    // 通过 RefCell 修改内部值
    data.borrow_mut().push(4);
    println!("修改后: {:?}", data.borrow());

    // 多个 Rc 共享可变数据
    let data2 = Rc::clone(&data);
    data2.borrow_mut().push(5);
    println!("data2 修改后: {:?}", data2.borrow());
    println!("data 同步看到: {:?}", data.borrow());

    println!("✅ RefCell<T> 提供内部可变性，但只在单线程使用\n");
    println!("⚠️  多线程可变共享用 Arc<Mutex<T>>\n");
}
