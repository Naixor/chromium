# MathML Layout Engine

基于 Chromium Blink 引擎的 MathML 布局算法 Rust 实现。

## 📖 项目简介

这是一个完整的、可运行的 MathML (Mathematical Markup Language) 布局引擎，使用 Rust 语言实现。该项目基于 Chromium Blink 渲染引擎中的 MathML 布局算法，符合 W3C MathML Core 规范。

## 🎯 功能特性

### 已实现的 MathML 元素布局算法

1. **脚本元素** (`<msub>`, `<msup>`, `<msubsup>`)
   - 上标/下标的垂直定位
   - 基于 OpenType MATH 表参数的间距计算
   - 斜体修正支持

2. **分数元素** (`<mfrac>`)
   - 分子/分母的垂直对齐
   - 分数线位置计算（基于数学轴）
   - Display style 和 inline style 支持

3. **根号元素** (`<msqrt>`, `<mroot>`)
   - 根号符号和被开方数的布局
   - 根指数支持（n 次方根）
   - 垂直间距和额外上升高度计算

4. **行元素** (`<mrow>`)
   - 水平布局和基线对齐
   - 子元素间距处理

### 核心特性

- ✅ **定点数运算**: 使用固定精度（1/64 像素）的 LayoutUnit 类型
- ✅ **基线对齐**: 完整的基线计算和对齐机制
- ✅ **OpenType MATH 表**: 模拟 OpenType MATH 表参数查询
- ✅ **片段构建**: FragmentBuilder 和 BoxFragmentBuilder 实现
- ✅ **最小/最大尺寸计算**: 支持内在尺寸计算

## 🏗️ 项目结构

```
mathml_layout/
├── Cargo.toml                    # 项目配置
├── README.md                     # 本文档
├── src/
│   ├── lib.rs                    # 库入口
│   ├── main.rs                   # 演示程序
│   ├── types.rs                  # 基础类型定义
│   ├── fragment.rs               # 片段构建器
│   ├── layout_utils.rs           # 布局工具函数
│   └── algorithms/               # 布局算法
│       ├── mod.rs                # 算法模块入口
│       ├── scripts.rs            # 脚本布局算法
│       ├── fraction.rs           # 分数布局算法
│       ├── radical.rs            # 根号布局算法
│       └── row.rs                # 行布局算法
```

## 🚀 快速开始

### 编译项目

```bash
cd mathml_layout
cargo build
```

### 运行演示

```bash
cargo run
```

输出示例：
```
=== MathML Layout Engine Demo ===

--- Demo 1: Superscript (x²) ---
  Result inline size: 18.80px
  Result block size: 21.81px
  Result baseline: 17.81px

--- Demo 2: Fraction (a/b) ---
  Result inline size: 12.00px
  Result block size: 30.70px
  Result baseline: 21.11px

--- Demo 3: Radical (√x) ---
  Result inline size: 19.59px
  Result block size: 18.22px
  Result baseline: 14.22px

--- Demo 4: Complex Expression (a + b = c) ---
  Result inline size: 59.19px
  Result block size: 16.00px
  Result baseline: 12.00px
```

### 运行测试

```bash
cargo test
```

## 📚 使用指南

### 1. 脚本元素布局（上标/下标）

```rust
use mathml_layout::*;

// 创建基础元素 "x"
let base = LayoutResult::new(
    PhysicalFragment::new(
        LayoutUnit::from_f32(10.0),
        LayoutUnit::from_f32(16.0),
    )
);

// 创建上标 "2"
let sup = LayoutResult::new(
    PhysicalFragment::new(
        LayoutUnit::from_f32(8.0),
        LayoutUnit::from_f32(12.0),
    )
);

// 创建上标布局算法
let mut algorithm = MathScriptsLayoutAlgorithm::new(16.0, MathMLElementType::MSup);
algorithm.add_child(base);
algorithm.add_child(sup);

// 执行布局
let result = algorithm.layout();

println!("Size: {}x{}", result.inline_size(), result.block_size());
```

### 2. 分数元素布局

```rust
use mathml_layout::*;

// 创建分子和分母
let numerator = LayoutResult::new(...);
let denominator = LayoutResult::new(...);

// 创建分数布局算法
let mut algorithm = MathFractionLayoutAlgorithm::new(16.0, false);
algorithm.set_numerator(numerator);
algorithm.set_denominator(denominator);

// 执行布局
let result = algorithm.layout();
```

### 3. 根号元素布局

```rust
use mathml_layout::*;

// 创建被开方数
let base = LayoutResult::new(...);

// 创建根号布局算法
let mut algorithm = MathRadicalLayoutAlgorithm::new(16.0, false);
algorithm.set_base(base);

// 可选：设置根指数（用于 n 次方根）
// algorithm.set_index(index);

// 执行布局
let result = algorithm.layout();
```

### 4. 行元素布局

```rust
use mathml_layout::*;

// 创建行布局算法
let mut algorithm = MathRowLayoutAlgorithm::new(16.0);

// 添加子元素
algorithm.add_child(element1);
algorithm.add_child(element2);
algorithm.add_child(element3);

// 执行布局
let result = algorithm.layout();
```

## 🔧 核心概念

### 1. LayoutUnit - 布局单位

`LayoutUnit` 是定点数类型，内部存储为 i32，精度为 1/64 像素：

```rust
let unit = LayoutUnit::from_f32(10.5);  // 创建
let pixels = unit.to_f32();              // 转换为浮点数

// 支持算术运算
let sum = unit1 + unit2;
let diff = unit1 - unit2;
let scaled = unit * 1.5;
```

### 2. BoxStrut - 盒子边距

表示盒子四边的边距（边框、内边距、外边距等）：

```rust
let strut = BoxStrut::new(
    LayoutUnit::from_f32(5.0),  // top
    LayoutUnit::from_f32(10.0), // right
    LayoutUnit::from_f32(5.0),  // bottom
    LayoutUnit::from_f32(10.0), // left
);

let inline_sum = strut.inline_sum();  // left + right
let block_sum = strut.block_sum();    // top + bottom
```

### 3. LogicalOffset - 逻辑偏移

在逻辑坐标系中表示位置（考虑写入方向）：

```rust
let offset = LogicalOffset::new(
    LayoutUnit::from_f32(20.0), // inline_offset (通常是 x)
    LayoutUnit::from_f32(10.0), // block_offset (通常是 y)
);
```

### 4. PhysicalFragment - 物理片段

表示布局后的物理片段：

```rust
let fragment = PhysicalFragment::new(
    LayoutUnit::from_f32(100.0), // inline_size (宽度)
    LayoutUnit::from_f32(50.0),  // block_size (高度)
);
```

### 5. BoxFragmentBuilder - 片段构建器

用于构建布局结果：

```rust
let mut builder = BoxFragmentBuilder::new();

// 设置尺寸
builder.set_inline_size(LayoutUnit::from_f32(100.0));
builder.set_block_size(LayoutUnit::from_f32(50.0));

// 设置基线
builder.set_baseline(LayoutUnit::from_f32(40.0));

// 添加子元素
builder.add_child(child_result, offset);

// 生成最终结果
let result = builder.to_box_fragment();
```

## 📐 布局算法详解

### 脚本布局算法

脚本布局算法处理上标和下标的定位：

1. **垂直偏移计算**
   - 下标向下偏移：`subscript_shift_down`
   - 上标向上偏移：`superscript_shift_up`
   - 基于 OpenType MATH 表参数

2. **间距约束**
   - 上下标之间的最小间距：`sub_superscript_gap_min`
   - 如果间距不足，优先向上推上标，必要时向下推下标

3. **斜体修正**
   - 下标的水平位置需要考虑基础元素的斜体修正值

### 分数布局算法

分数布局算法处理分子、分母和分数线的布局：

1. **轴高度（Axis Height）**
   - 分数线位于数学轴的位置
   - 通常是 x-height 的一半

2. **垂直偏移**
   - 分子向上偏移：`numerator_shift_up`
   - 分母向下偏移：`denominator_shift_down`
   - Display style 和 inline style 使用不同的参数

3. **间距约束**
   - 分数线到分子底部的最小间距：`numerator_gap_min`
   - 分数线到分母顶部的最小间距：`denominator_gap_min`

4. **水平对齐**
   - 分子和分母相对于分数线居中对齐

### 根号布局算法

根号布局算法处理根号符号、被开方数和根指数：

1. **垂直间距**
   - 根号符号顶部到被开方数的间距：`vertical_gap`
   - 额外的上升高度：`extra_ascender`

2. **根指数定位**
   - 根指数缩小显示（约 0.6 倍）
   - 位于根号符号的左上方
   - 使用 `kern_before_degree` 和 `kern_after_degree` 调整水平间距

3. **根号符号尺寸**
   - 简化实现：近似为字体大小的 0.6 倍

### 行布局算法

行布局算法处理水平排列的子元素：

1. **基线对齐**
   - 所有子元素按基线对齐
   - 计算最大上升和下降高度

2. **水平布局**
   - 子元素从左到右依次排列
   - 元素之间添加适当间距

## 🎨 OpenType MATH 表参数

本项目模拟了 OpenType MATH 表中的常量，提供布局参数的回退值：

| 参数 | 用途 | 回退值 |
|------|------|--------|
| `SubscriptShiftDown` | 下标向下偏移 | x-height × 0.3 |
| `SuperscriptShiftUp` | 上标向上偏移 | x-height × 0.6 |
| `SubSuperscriptGapMin` | 上下标最小间距 | x-height × 0.15 |
| `FractionRuleThickness` | 分数线粗细 | font-size × 0.04 |
| `FractionNumeratorShiftUp` | 分子向上偏移 | x-height × 0.7 |
| `FractionDenominatorShiftDown` | 分母向下偏移 | x-height × 0.7 |
| `RadicalVerticalGap` | 根号垂直间距 | font-size × 0.05 |
| `RadicalRuleThickness` | 根号线粗细 | font-size × 0.04 |
| `AxisHeight` | 数学轴高度 | x-height × 0.5 |

完整的参数列表请参见 `src/layout_utils.rs` 中的 `get_math_constant()` 函数。

## 🧪 测试

项目包含单元测试，测试基础类型的运算：

```bash
cargo test
```

测试内容包括：
- LayoutUnit 的算术运算
- BoxStrut 的尺寸计算
- 各种布局算法的基本功能

## 📖 参考资料

- [W3C MathML Core Specification](https://www.w3.org/TR/mathml-core/)
- [Chromium Blink MathML Layout](https://source.chromium.org/chromium/chromium/src/+/main:third_party/blink/renderer/core/layout/mathml/)
- [OpenType MATH Table Specification](https://docs.microsoft.com/en-us/typography/opentype/spec/math)

## 🔮 未来改进

- [ ] 实现 `<munderover>` (上下划线)
- [ ] 实现 `<mpadded>` (填充)
- [ ] 实现 `<mmultiscripts>` (多重脚本) 的完整支持
- [ ] 添加运算符拉伸 (operator stretching)
- [ ] 实际的 OpenType MATH 表解析
- [ ] 更多的布局优化
- [ ] 完整的 MathML 元素支持

## 📄 许可证

本项目基于 Chromium Blink 引擎的 MathML 布局实现，采用 BSD-style 许可证。

原始 Chromium 代码版权归 The Chromium Authors 所有。

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

## 📧 联系

如有问题或建议，请提交 GitHub Issue。
