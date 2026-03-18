// ============================================================
// 第4章：无继承的面向对象设计
// 文档章节：4.1 - 4.2
// ============================================================
// 运行方式：cargo run --bin ch04_oop

use std::any::Any;
use std::cell::Cell;

fn main() {
    println!("=== 第4章：无继承的面向对象设计 ===\n");

    demo_struct_and_impl();
    demo_trait_definition();
    demo_trait_bounds();
    demo_generic();
    demo_composite_pattern();
    demo_strategy_pattern();
    demo_visitor_pattern();
}

// ------------------------------------------------------------
// 示例1：结构体与 impl 方法
// ------------------------------------------------------------
fn demo_struct_and_impl() {
    println!("--- 示例1：结构体与 impl 方法 ---");

    struct Button {
        label: String,
        width: u32,
        height: u32,
        enabled: bool,
    }

    impl Button {
        fn new(label: &str) -> Self {
            Button {
                label: label.to_string(),
                width: 100,
                height: 30,
                enabled: true,
            }
        }

        fn click(&self) {
            if self.enabled {
                println!("按钮 '{}' 被点击!", self.label);
            }
        }

        fn set_enabled(&mut self, enabled: bool) {
            self.enabled = enabled;
        }
    }

    let mut btn = Button::new("提交");
    btn.click();
    btn.set_enabled(false);
    btn.click();

    println!("✅ Rust 通过 struct + impl 实现封装，无继承\n");
}

// ------------------------------------------------------------
// 示例2：Trait 定义与实现
// ------------------------------------------------------------
fn demo_trait_definition() {
    println!("--- 示例2：Trait 定义与实现 ---");

    // 定义可渲染组件的 Trait
    trait Renderable {
        fn render(&self);
        fn get_bounds(&self) -> (u32, u32, u32, u32);
    }

    struct Label {
        text: String,
        font_size: u32,
    }

    impl Renderable for Label {
        fn render(&self) {
            println!("渲染标签: '{}' (字体大小: {})", self.text, self.font_size);
        }

        fn get_bounds(&self) -> (u32, u32, u32, u32) {
            (0, 0, 200, 20)
        }
    }

    let label = Label {
        text: "Hello".to_string(),
        font_size: 16,
    };
    label.render();
    let bounds = label.get_bounds();
    println!("边界: {:?}", bounds);

    println!("✅ Trait 定义行为接口，类似于 Java 的 interface\n");
}

// ------------------------------------------------------------
// 示例3：Trait 约束（泛型）
// ------------------------------------------------------------
fn demo_trait_bounds() {
    println!("--- 示例3：Trait 约束 ---");

    trait Draw {
        fn draw(&self);
    }

    struct Circle {
        radius: f64,
    }
    struct Square {
        side: f64,
    }

    impl Draw for Circle {
        fn draw(&self) {
            println!("绘制圆形 (半径: {})", self.radius);
        }
    }

    impl Draw for Square {
        fn draw(&self) {
            println!("绘制正方形 (边长: {})", self.side);
        }
    }

    // 泛型函数 + Trait 约束（静态分发：同类型）
    fn render_all_same<T: Draw>(items: &[T]) {
        for item in items {
            item.draw();
        }
    }

    let shapes: Vec<Box<dyn Draw>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Square { side: 10.0 }),
    ];

    // 静态分发（泛型）：同类型
    let circles = [Circle { radius: 3.0 }, Circle { radius: 4.0 }];
    render_all_same(&circles);

    // 动态分发（Trait 对象）：不同类型
    for shape in &shapes {
        shape.draw();
    }

    println!("✅ 泛型实现静态分发（零开销），dyn Trait 实现动态分发\n");
}

// ------------------------------------------------------------
// 示例4：泛型编程
// ------------------------------------------------------------
fn demo_generic() {
    println!("--- 示例4：泛型编程 ---");

    struct Container<T> {
        value: T,
    }

    impl<T> Container<T> {
        fn new(value: T) -> Self {
            Container { value }
        }

        fn get_value(&self) -> &T {
            &self.value
        }
    }

    // 特定类型的实现
    impl Container<String> {
        fn to_uppercase(&mut self) {
            self.value = self.value.to_uppercase();
        }
    }

    let mut c1 = Container::new(42);
    println!("c1 value: {}", c1.get_value());

    let mut c2 = Container::new("hello".to_string());
    c2.to_uppercase();
    println!("c2 value: {}", c2.get_value());

    println!("✅ 泛型允许编写灵活、类型安全的代码\n");
}

// ------------------------------------------------------------
// 示例5：组合模式（Composite Pattern）
// ------------------------------------------------------------
fn demo_composite_pattern() {
    println!("--- 示例5：组合模式 ---");

    trait UIComponent {
        fn render(&self);
        fn add_child(&mut self, child: Box<dyn UIComponent>);
    }

    struct Panel {
        children: Vec<Box<dyn UIComponent>>,
        background: String,
    }

    struct Label {
        text: String,
    }

    impl UIComponent for Panel {
        fn render(&self) {
            println!("渲染面板 (背景: {})", self.background);
            for child in &self.children {
                child.render();
            }
        }

        fn add_child(&mut self, child: Box<dyn UIComponent>) {
            self.children.push(child);
        }
    }

    impl UIComponent for Label {
        fn render(&self) {
            println!("  - 标签: {}", self.text);
        }

        fn add_child(&mut self, _child: Box<dyn UIComponent>) {
            println!("  标签不支持子组件");
        }
    }

    let mut root = Box::new(Panel {
        children: Vec::new(),
        background: "white".to_string(),
    });

    root.add_child(Box::new(Label {
        text: "标题".to_string(),
    }));
    root.add_child(Box::new(Label {
        text: "内容".to_string(),
    }));

    root.render();

    println!("✅ 组合模式：用 'has-a' 替代 'is-a'\n");
}

// ------------------------------------------------------------
// 示例6：策略模式（Strategy Pattern）
// ------------------------------------------------------------
fn demo_strategy_pattern() {
    println!("--- 示例6：策略模式 ---");

    trait SortStrategy {
        fn sort(&self, data: &mut Vec<i32>);
    }

    struct QuickSort;
    impl SortStrategy for QuickSort {
        fn sort(&self, data: &mut Vec<i32>) {
            println!("使用快速排序");
            data.sort();
        }
    }

    struct BubbleSort;
    impl SortStrategy for BubbleSort {
        fn sort(&self, data: &mut Vec<i32>) {
            println!("使用冒泡排序");
            let len = data.len();
            for i in 0..len {
                for j in 0..len - 1 - i {
                    if data[j] > data[j + 1] {
                        data.swap(j, j + 1);
                    }
                }
            }
        }
    }

    struct Sorter {
        strategy: Box<dyn SortStrategy>,
    }

    impl Sorter {
        fn new(strategy: Box<dyn SortStrategy>) -> Self {
            Sorter { strategy }
        }

        fn set_strategy(&mut self, strategy: Box<dyn SortStrategy>) {
            self.strategy = strategy;
        }

        fn sort(&self, data: &mut Vec<i32>) {
            self.strategy.sort(data);
        }
    }

    let mut data = vec![64, 34, 25, 12, 22];
    let mut sorter = Sorter::new(Box::new(QuickSort));
    sorter.sort(&mut data.clone());

    sorter.set_strategy(Box::new(BubbleSort));
    sorter.sort(&mut data.clone());

    println!("✅ 策略模式：算法可互换，无需继承\n");
}

// ------------------------------------------------------------
// 示例7：访问者模式（Visitor Pattern）
// ------------------------------------------------------------
fn demo_visitor_pattern() {
    println!("--- 示例7：访问者模式 ---");

    trait GameEntity {
        fn accept(&self, visitor: &dyn EntityVisitor);
    }

    struct Player {
        name: String,
        health: u32,
    }
    struct Enemy {
        kind: String,
        damage: u32,
    }

    trait EntityVisitor {
        fn visit_player(&self, player: &Player);
        fn visit_enemy(&self, enemy: &Enemy);
    }

    impl GameEntity for Player {
        fn accept(&self, visitor: &dyn EntityVisitor) {
            visitor.visit_player(self);
        }
    }

    impl GameEntity for Enemy {
        fn accept(&self, visitor: &dyn EntityVisitor) {
            visitor.visit_enemy(self);
        }
    }

    struct StatsVisitor {
        player_count: Cell<usize>,
        enemy_count: Cell<usize>,
    }

    impl StatsVisitor {
        fn new() -> Self {
            StatsVisitor {
                player_count: Cell::new(0),
                enemy_count: Cell::new(0),
            }
        }
    }

    impl EntityVisitor for StatsVisitor {
        fn visit_player(&self, player: &Player) {
            println!("访问玩家: {}", player.name);
            self.player_count.set(self.player_count.get() + 1);
        }

        fn visit_enemy(&self, enemy: &Enemy) {
            println!("访问敌人: {}", enemy.kind);
            self.enemy_count.set(self.enemy_count.get() + 1);
        }
    }

    let entities: Vec<Box<dyn GameEntity>> = vec![
        Box::new(Player {
            name: "Hero".into(),
            health: 100,
        }),
        Box::new(Enemy {
            kind: "Orc".into(),
            damage: 20,
        }),
        Box::new(Enemy {
            kind: "Goblin".into(),
            damage: 10,
        }),
    ];

    let stats = StatsVisitor::new();
    for entity in &entities {
        entity.accept(&stats);
    }

    println!(
        "玩家数: {}, 敌人数: {}",
        stats.player_count.get(),
        stats.enemy_count.get()
    );

    println!("✅ 访问者模式：在不修改类的情况下添加新操作\n");
}
