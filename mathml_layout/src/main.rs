//! MathML 布局演示程序
//!
//! 此程序演示如何使用 MathML 布局算法

use mathml_layout::*;

fn main() {
    println!("=== MathML Layout Engine Demo ===\n");

    // 演示 1: 简单的上标
    demo_superscript();

    // 演示 2: 分数
    demo_fraction();

    // 演示 3: 根号
    demo_radical();

    // 演示 4: 复杂表达式（行布局）
    demo_complex_expression();

    println!("\n=== Demo Complete ===");
}

/// 演示上标布局: x²
fn demo_superscript() {
    println!("--- Demo 1: Superscript (x²) ---");

    let font_size = 16.0;

    // 创建基础元素 "x"
    let base_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(10.0), // 宽度
        LayoutUnit::from_f32(16.0), // 高度
    );
    let mut base_fragment = base_fragment;
    base_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let base = LayoutResult::new(base_fragment);

    // 创建上标 "2"
    let sup_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(8.0),  // 宽度（较小）
        LayoutUnit::from_f32(12.0), // 高度（较小）
    );
    let mut sup_fragment = sup_fragment;
    sup_fragment.baseline = Some(LayoutUnit::from_f32(9.0));
    let sup = LayoutResult::new(sup_fragment);

    // 创建上标布局算法
    let mut algorithm = MathScriptsLayoutAlgorithm::new(font_size, MathMLElementType::MSup);
    algorithm.add_child(base);
    algorithm.add_child(sup);

    // 执行布局
    let result = algorithm.layout();

    println!("  Result inline size: {:.2}px", result.inline_size().to_f32());
    println!("  Result block size: {:.2}px", result.block_size().to_f32());
    if let Some(baseline) = result.physical_fragment().baseline() {
        println!("  Result baseline: {:.2}px", baseline.to_f32());
    }
    println!();
}

/// 演示分数布局: a/b
fn demo_fraction() {
    println!("--- Demo 2: Fraction (a/b) ---");

    let font_size = 16.0;

    // 创建分子 "a"
    let numerator_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(10.0),
        LayoutUnit::from_f32(16.0),
    );
    let mut numerator_fragment = numerator_fragment;
    numerator_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let numerator = LayoutResult::new(numerator_fragment);

    // 创建分母 "b"
    let denominator_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(12.0),
        LayoutUnit::from_f32(16.0),
    );
    let mut denominator_fragment = denominator_fragment;
    denominator_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let denominator = LayoutResult::new(denominator_fragment);

    // 创建分数布局算法
    let mut algorithm = MathFractionLayoutAlgorithm::new(font_size, false);
    algorithm.set_numerator(numerator);
    algorithm.set_denominator(denominator);

    // 执行布局
    let result = algorithm.layout();

    println!("  Result inline size: {:.2}px", result.inline_size().to_f32());
    println!("  Result block size: {:.2}px", result.block_size().to_f32());
    if let Some(baseline) = result.physical_fragment().baseline() {
        println!("  Result baseline: {:.2}px", baseline.to_f32());
    }
    println!();
}

/// 演示根号布局: √x
fn demo_radical() {
    println!("--- Demo 3: Radical (√x) ---");

    let font_size = 16.0;

    // 创建被开方数 "x"
    let base_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(10.0),
        LayoutUnit::from_f32(16.0),
    );
    let mut base_fragment = base_fragment;
    base_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let base = LayoutResult::new(base_fragment);

    // 创建根号布局算法
    let mut algorithm = MathRadicalLayoutAlgorithm::new(font_size, false);
    algorithm.set_base(base);

    // 执行布局
    let result = algorithm.layout();

    println!("  Result inline size: {:.2}px", result.inline_size().to_f32());
    println!("  Result block size: {:.2}px", result.block_size().to_f32());
    if let Some(baseline) = result.physical_fragment().baseline() {
        println!("  Result baseline: {:.2}px", baseline.to_f32());
    }
    println!();
}

/// 演示复杂表达式: a + b = c
fn demo_complex_expression() {
    println!("--- Demo 4: Complex Expression (a + b = c) ---");

    let font_size = 16.0;

    // 创建元素 "a"
    let a_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(10.0),
        LayoutUnit::from_f32(16.0),
    );
    let mut a_fragment = a_fragment;
    a_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let a = LayoutResult::new(a_fragment);

    // 创建运算符 "+"
    let plus_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(12.0),
        LayoutUnit::from_f32(16.0),
    );
    let mut plus_fragment = plus_fragment;
    plus_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let plus = LayoutResult::new(plus_fragment);

    // 创建元素 "b"
    let b_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(12.0),
        LayoutUnit::from_f32(16.0),
    );
    let mut b_fragment = b_fragment;
    b_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let b = LayoutResult::new(b_fragment);

    // 创建等号 "="
    let eq_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(12.0),
        LayoutUnit::from_f32(16.0),
    );
    let mut eq_fragment = eq_fragment;
    eq_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let eq = LayoutResult::new(eq_fragment);

    // 创建元素 "c"
    let c_fragment = PhysicalFragment::new(
        LayoutUnit::from_f32(10.0),
        LayoutUnit::from_f32(16.0),
    );
    let mut c_fragment = c_fragment;
    c_fragment.baseline = Some(LayoutUnit::from_f32(12.0));
    let c = LayoutResult::new(c_fragment);

    // 创建行布局算法
    let mut algorithm = MathRowLayoutAlgorithm::new(font_size);
    algorithm.add_child(a);
    algorithm.add_child(plus);
    algorithm.add_child(b);
    algorithm.add_child(eq);
    algorithm.add_child(c);

    // 执行布局
    let result = algorithm.layout();

    println!("  Result inline size: {:.2}px", result.inline_size().to_f32());
    println!("  Result block size: {:.2}px", result.block_size().to_f32());
    if let Some(baseline) = result.physical_fragment().baseline() {
        println!("  Result baseline: {:.2}px", baseline.to_f32());
    }
    println!("  Number of children: {}", result.children.len());
    println!();
}
