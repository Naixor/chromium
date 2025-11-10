# MathML Layout Engine - 架构设计文档

## 📋 目录

1. [总体架构](#总体架构)
2. [核心类型系统](#核心类型系统)
3. [布局算法详解](#布局算法详解)
4. [代码对应关系](#代码对应关系)
5. [实现细节](#实现细节)

## 总体架构

### 架构图

```
┌─────────────────────────────────────────────────────────┐
│                    MathML Layout Engine                  │
├─────────────────────────────────────────────────────────┤
│                                                           │
│  ┌───────────┐   ┌──────────────┐   ┌───────────────┐  │
│  │   Types   │   │   Fragment   │   │ LayoutUtils   │  │
│  │           │   │              │   │               │  │
│  │ LayoutUnit│   │ FragmentBuilder │ MathConstants │  │
│  │ BoxStrut  │   │ BoxFragmentBuilder ParameterCalc│  │
│  │ LogicalOff│   │ PhysicalFragment  Validation    │  │
│  └───────────┘   └──────────────┘   └───────────────┘  │
│                                                           │
│  ┌─────────────────────────────────────────────────┐    │
│  │              Layout Algorithms                   │    │
│  │                                                   │    │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐      │    │
│  │  │ Scripts  │  │ Fraction │  │ Radical  │      │    │
│  │  │          │  │          │  │          │      │    │
│  │  │ MSub     │  │ MFrac    │  │ MSqrt    │      │    │
│  │  │ MSup     │  │          │  │ MRoot    │      │    │
│  │  │ MSubSup  │  │          │  │          │      │    │
│  │  └──────────┘  └──────────┘  └──────────┘      │    │
│  │                                                   │    │
│  │  ┌──────────┐                                    │    │
│  │  │   Row    │                                    │    │
│  │  │          │                                    │    │
│  │  │  MRow    │                                    │    │
│  │  └──────────┘                                    │    │
│  └─────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────┘
```

### 模块职责

| 模块 | 文件 | 职责 |
|------|------|------|
| Types | `types.rs` | 定义基础类型：LayoutUnit, BoxStrut, LogicalOffset 等 |
| Fragment | `fragment.rs` | 片段构建和布局结果管理 |
| LayoutUtils | `layout_utils.rs` | 布局工具函数、参数计算、验证 |
| Algorithms | `algorithms/*.rs` | 各种 MathML 元素的布局算法实现 |

## 核心类型系统

### 1. LayoutUnit - 定点数布局单位

#### Chromium 原始实现
```cpp
// third_party/blink/renderer/platform/geometry/layout_unit.h
class LayoutUnit {
 private:
  static constexpr int kFixedPointDenominator = 64;
  int value_;  // 内部存储
};
```

#### Rust 实现
```rust
// src/types.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutUnit(i32);

impl LayoutUnit {
    pub const FIXED_POINT_DENOMINATOR: i32 = 64;

    pub fn from_f32(value: f32) -> Self {
        Self((value * Self::FIXED_POINT_DENOMINATOR as f32) as i32)
    }

    pub fn to_f32(self) -> f32 {
        self.0 as f32 / Self::FIXED_POINT_DENOMINATOR as f32
    }
}
```

**设计要点**：
- 使用定点数避免浮点运算的精度问题
- 1/64 像素的精度足够布局计算
- 支持算术运算符重载

### 2. BoxStrut - 盒模型边距

#### Chromium 原始实现
```cpp
// third_party/blink/renderer/core/layout/geometry/box_strut.h
struct BoxStrut {
  LayoutUnit top;
  LayoutUnit right;
  LayoutUnit bottom;
  LayoutUnit left;

  LayoutUnit InlineSum() const { return left + right; }
  LayoutUnit BlockSum() const { return top + bottom; }
};
```

#### Rust 实现
```rust
// src/types.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoxStrut {
    pub top: LayoutUnit,
    pub right: LayoutUnit,
    pub bottom: LayoutUnit,
    pub left: LayoutUnit,
}

impl BoxStrut {
    pub fn inline_sum(self) -> LayoutUnit {
        self.left + self.right
    }

    pub fn block_sum(self) -> LayoutUnit {
        self.top + self.bottom
    }
}
```

### 3. FragmentBuilder - 片段构建器

#### Chromium 原始实现
```cpp
// third_party/blink/renderer/core/layout/fragment_builder.h
class FragmentBuilder {
 protected:
  std::optional<LayoutUnit> inline_size_;
  std::optional<LayoutUnit> block_size_;
  HashMap<BaselineType, LayoutUnit> baselines_;
};
```

#### Rust 实现
```rust
// src/fragment.rs
pub struct FragmentBuilder {
    pub inline_size: Option<LayoutUnit>,
    pub block_size: Option<LayoutUnit>,
    pub baselines: HashMap<BaselineType, LayoutUnit>,
    // ... 其他字段
}
```

## 布局算法详解

### 1. 脚本布局算法 (Scripts)

#### 对应的 Chromium 文件
- `third_party/blink/renderer/core/layout/mathml/math_scripts_layout_algorithm.cc`
- `third_party/blink/renderer/core/layout/mathml/math_scripts_layout_algorithm.h`

#### 核心流程

```
输入: 基础元素 + 上标/下标元素
  ↓
1. 提取基础元素度量 (inline_size, ascent, descent)
  ↓
2. 提取脚本元素度量
  ↓
3. 计算垂直偏移
   ├─ 获取 OpenType MATH 参数
   ├─ 计算下标偏移: subscript_shift_down
   ├─ 计算上标偏移: superscript_shift_up
   └─ 确保上下标间距 >= sub_superscript_gap_min
  ↓
4. 定位子元素
   ├─ 基础元素: baseline 对齐
   ├─ 下标: 向下偏移 + 斜体修正
   └─ 上标: 向上偏移
  ↓
5. 计算容器尺寸
   ├─ inline_size = base + scripts + spacing
   ├─ block_size = max_ascent + max_descent
   └─ baseline = max_ascent
  ↓
输出: LayoutResult
```

#### Chromium 关键代码段
```cpp
// math_scripts_layout_algorithm.cc: GetVerticalMetrics()
void MathScriptsLayoutAlgorithm::GetVerticalMetrics(
    const ChildAndMetrics& base_metrics,
    std::optional<ChildAndMetrics> sub_metrics,
    std::optional<ChildAndMetrics> sup_metrics,
    VerticalMetrics& metrics) {

  ScriptsVerticalParameters parameters =
      GetScriptsVerticalParameters(Style());

  if (sub_metrics) {
    metrics.sub_shift = std::max(
        parameters.subscript_shift_down,
        base_metrics.descent + parameters.subscript_baseline_drop_min);
  }

  if (sup_metrics) {
    metrics.sup_shift = std::max(
        parameters.superscript_shift_up,
        base_metrics.ascent - parameters.superscript_baseline_drop_max);
  }

  // 确保上下标间距
  if (sub_metrics && sup_metrics) {
    LayoutUnit gap = (metrics.sub_shift - sub_metrics->ascent) -
                     (sup_metrics->descent - metrics.sup_shift);
    if (gap < parameters.sub_superscript_gap_min) {
      // 调整偏移...
    }
  }
}
```

#### Rust 实现对应
```rust
// src/algorithms/scripts.rs
fn get_vertical_metrics(
    &self,
    base_metrics: &ChildMetrics,
    sub_metrics: Option<&ChildMetrics>,
    sup_metrics: Option<&ChildMetrics>,
) -> VerticalMetrics {
    let params = ScriptsVerticalParameters::from_font(self.font_size);

    let mut metrics = VerticalMetrics {
        sub_shift: LayoutUnit::zero(),
        sup_shift: LayoutUnit::zero(),
        ascent: base_metrics.ascent,
        descent: base_metrics.descent,
    };

    match (sub_metrics, sup_metrics) {
        (Some(sub), Some(sup)) => {
            // 计算初始偏移
            metrics.sub_shift = params.subscript_shift_down
                .max(base_metrics.descent + params.subscript_baseline_drop_min);
            metrics.sup_shift = params.superscript_shift_up
                .max(base_metrics.ascent - params.superscript_baseline_drop_max);

            // 计算并确保最小间距
            let gap = (metrics.sub_shift - sub.ascent)
                    - (sup.descent - metrics.sup_shift);
            if gap < params.sub_superscript_gap_min {
                let adjustment = params.sub_superscript_gap_min - gap;
                // 优先向上推上标
                let sup_adjustment = adjustment.min(
                    params.superscript_bottom_min + sup.descent - metrics.sup_shift
                );
                metrics.sup_shift = metrics.sup_shift + sup_adjustment;
                // 如果还不够，向下推下标
                let remaining = adjustment - sup_adjustment;
                if remaining > LayoutUnit::zero() {
                    metrics.sub_shift = metrics.sub_shift + remaining;
                }
            }
        }
        // ... 其他情况
    }

    metrics
}
```

### 2. 分数布局算法 (Fraction)

#### 对应的 Chromium 文件
- `third_party/blink/renderer/core/layout/mathml/math_fraction_layout_algorithm.cc`

#### 核心流程

```
输入: 分子 + 分母
  ↓
1. 提取分子和分母度量
  ↓
2. 获取分数参数
   ├─ axis_height (数学轴高度)
   ├─ rule_thickness (分数线粗细)
   ├─ numerator_shift_up
   └─ denominator_shift_down
  ↓
3. 计算并调整垂直偏移
   ├─ 分子到分数线的间距 >= numerator_gap_min
   └─ 分母到分数线的间距 >= denominator_gap_min
  ↓
4. 居中对齐分子和分母
  ↓
5. 计算容器尺寸
   ├─ inline_size = max(分子宽度, 分母宽度)
   ├─ ascent = numerator_shift + numerator.ascent
   ├─ descent = denominator_shift + denominator.descent
   └─ baseline = ascent
  ↓
输出: LayoutResult
```

#### 关键公式

**分数线位置**：
```
axis_height = x-height × 0.5
```

**分子位置**：
```
numerator_block_offset = ascent - numerator_shift - numerator.ascent
```

**分母位置**：
```
denominator_block_offset = ascent + denominator_shift - denominator.ascent
```

**水平居中**：
```
numerator_inline_offset = (container_width - numerator_width) / 2
denominator_inline_offset = (container_width - denominator_width) / 2
```

### 3. 根号布局算法 (Radical)

#### 对应的 Chromium 文件
- `third_party/blink/renderer/core/layout/mathml/math_radical_layout_algorithm.cc`

#### 核心流程

```
输入: 被开方数 + [可选]根指数
  ↓
1. 提取被开方数度量
  ↓
2. 获取根号参数
   ├─ vertical_gap
   ├─ rule_thickness
   ├─ extra_ascender
   ├─ kern_before_degree
   └─ kern_after_degree
  ↓
3. 计算根号符号尺寸
   radical_operator_inline_size ≈ font_size × 0.6
  ↓
4. 如果有根指数
   ├─ 缩小根指数 (scale ≈ 0.6)
   ├─ 定位在根号符号左上方
   └─ 添加 kern 间距
  ↓
5. 计算被开方数位置
   base_ascent = base.ascent + vertical_gap + rule_thickness + extra_ascender
  ↓
6. 计算容器尺寸
  ↓
输出: LayoutResult
```

### 4. 行布局算法 (Row)

#### 对应的 Chromium 文件
- `third_party/blink/renderer/core/layout/mathml/math_row_layout_algorithm.cc`

#### 核心流程

```
输入: 子元素列表
  ↓
1. 第一遍遍历：计算最大 ascent 和 descent
  ↓
2. 第二遍遍历：定位每个子元素
   ├─ 基线对齐
   ├─ 水平累加位置
   └─ 添加元素间距
  ↓
3. 计算容器尺寸
  ↓
输出: LayoutResult
```

## 代码对应关系

### Chromium → Rust 映射表

| Chromium 文件 | Rust 文件 | 说明 |
|--------------|-----------|------|
| `layout_unit.h` | `types.rs::LayoutUnit` | 布局单位 |
| `box_strut.h` | `types.rs::BoxStrut` | 盒子边距 |
| `logical_offset.h` | `types.rs::LogicalOffset` | 逻辑偏移 |
| `fragment_builder.h` | `fragment.rs::FragmentBuilder` | 片段构建器基类 |
| `box_fragment_builder.h` | `fragment.rs::BoxFragmentBuilder` | 盒子片段构建器 |
| `physical_fragment.h` | `fragment.rs::PhysicalFragment` | 物理片段 |
| `layout_result.h` | `fragment.rs::LayoutResult` | 布局结果 |
| `math_layout_utils.cc` | `layout_utils.rs` | MathML 布局工具 |
| `math_scripts_layout_algorithm.cc` | `algorithms/scripts.rs` | 脚本布局 |
| `math_fraction_layout_algorithm.cc` | `algorithms/fraction.rs` | 分数布局 |
| `math_radical_layout_algorithm.cc` | `algorithms/radical.rs` | 根号布局 |
| `math_row_layout_algorithm.cc` | `algorithms/row.rs` | 行布局 |

### OpenType MATH 表参数

| Chromium 常量名 | Rust 枚举 | 回退值计算 |
|----------------|-----------|-----------|
| `kSubscriptShiftDown` | `MathConstants::SubscriptShiftDown` | `x_height * 0.3` |
| `kSuperscriptShiftUp` | `MathConstants::SuperscriptShiftUp` | `x_height * 0.6` |
| `kSubSuperscriptGapMin` | `MathConstants::SubSuperscriptGapMin` | `x_height * 0.15` |
| `kFractionRuleThickness` | `MathConstants::FractionRuleThickness` | `font_size * 0.04` |
| `kAxisHeight` | `MathConstants::AxisHeight` | `x_height * 0.5` |

完整的参数映射参见 `src/layout_utils.rs::get_math_constant()`。

## 实现细节

### 1. 定点数精度

为什么使用 1/64 像素精度？

- **足够的精度**: 对于屏幕渲染，1/64 像素（约 0.015625 像素）的精度完全足够
- **高效的运算**: 使用位移操作可以快速完成乘除法
- **避免浮点误差**: 布局计算中的累积误差会导致对齐问题

```rust
// 内部表示: 10.5px = 672 (10.5 * 64)
let unit = LayoutUnit::from_f32(10.5);  // LayoutUnit(672)

// 转回浮点数: 672 / 64 = 10.5
let pixels = unit.to_f32();  // 10.5
```

### 2. 基线对齐

基线对齐是 MathML 布局的核心概念：

```
     ┌─────┐
     │  a  │  ← ascent (上升高度)
─────┴─────┴───── baseline (基线)
              │
              │  ← descent (下降高度)
```

**关键点**：
- 所有元素按基线对齐
- 容器的基线 = max_ascent
- 子元素的 block_offset = container_baseline - child_baseline

```rust
// 基线对齐计算
let block_offset = max_ascent - child_metrics.ascent;
```

### 3. 分数线位置计算

分数线位于"数学轴"上，通常是 x-height 的一半：

```
     ┌─────┐
     │  a  │  分子
     ├─────┤  ← 分数线 (在 axis_height)
     │  b  │  分母
     └─────┘
```

```rust
let axis_height = get_math_constant(font_size, MathConstants::AxisHeight);
let half_rule = rule_thickness / 2.0;

// 分子到分数线顶部的距离
let numerator_gap = (numerator_shift - numerator_descent)
                  - (axis_height + half_rule);

// 分母到分数线底部的距离
let denominator_gap = (axis_height - half_rule)
                    - (denominator_shift - denominator_ascent);
```

### 4. 上下标间距调整

W3C MathML Core 规范要求上下标之间有最小间距：

```
      ²  ← 上标
     x
      ₂  ← 下标
```

调整策略：
1. 首先尝试向上推上标
2. 如果上标已经到达极限，向下推下标

```rust
let gap = (sub_shift - sub.ascent) - (sup.descent - sup_shift);

if gap < min_gap {
    let adjustment = min_gap - gap;

    // 优先向上推上标
    let sup_adjustment = adjustment.min(
        sup_bottom_min + sup.descent - sup_shift
    );
    sup_shift = sup_shift + sup_adjustment;

    // 剩余部分向下推下标
    let remaining = adjustment - sup_adjustment;
    if remaining > LayoutUnit::zero() {
        sub_shift = sub_shift + remaining;
    }
}
```

### 5. 片段构建流程

```
1. 创建 BoxFragmentBuilder
   ↓
2. 添加子元素
   builder.add_child(child, offset)
   ↓
3. 设置尺寸
   builder.set_inline_size(...)
   builder.set_block_size(...)
   ↓
4. 设置基线
   builder.set_baseline(...)
   ↓
5. 生成最终结果
   let result = builder.to_box_fragment()
```

这个流程确保了所有必要的布局信息都被正确设置。

## 性能考虑

### 1. 避免多次遍历

行布局算法使用两遍遍历：
- 第一遍：计算最大尺寸
- 第二遍：定位子元素

这比多次遍历更高效。

### 2. 定点数运算

使用整数运算代替浮点运算，提高性能并避免精度问题。

### 3. 参数缓存

在实际应用中，OpenType MATH 表参数应该被缓存，避免重复查询。

## 扩展性

### 添加新的布局算法

1. 在 `src/algorithms/` 下创建新文件
2. 实现布局算法结构体
3. 实现 `layout()` 和 `compute_min_max_sizes()` 方法
4. 在 `src/algorithms/mod.rs` 中导出

示例：
```rust
// src/algorithms/underover.rs
pub struct MathUnderOverLayoutAlgorithm {
    pub font_size: f32,
    pub base: Option<LayoutResult>,
    pub underscript: Option<LayoutResult>,
    pub overscript: Option<LayoutResult>,
}

impl MathUnderOverLayoutAlgorithm {
    pub fn layout(&self) -> LayoutResult {
        // 实现布局逻辑
    }
}
```

### 添加新的 MATH 表参数

在 `src/types.rs` 的 `MathConstants` 枚举中添加新常量，然后在 `src/layout_utils.rs` 的 `get_math_constant()` 中添加对应的回退值。

## 调试技巧

### 1. 打印布局信息

```rust
println!("Layout result:");
println!("  Size: {}x{}", result.inline_size(), result.block_size());
println!("  Baseline: {:?}", result.physical_fragment().baseline());
println!("  Children: {}", result.children.len());
```

### 2. 可视化度量

```rust
let metrics = extract_child_metrics(&child);
println!("Child metrics:");
println!("  Inline: {}", metrics.inline_size.to_f32());
println!("  Ascent: {}", metrics.ascent.to_f32());
println!("  Descent: {}", metrics.descent.to_f32());
```

### 3. 验证间距

```rust
let gap = (sub_shift - sub.ascent) - (sup.descent - sup_shift);
assert!(gap >= min_gap, "Gap too small: {} < {}", gap.to_f32(), min_gap.to_f32());
```

## 总结

本架构文档详细说明了 MathML 布局引擎的设计和实现：

1. **类型系统**: 使用 Rust 的类型系统确保类型安全
2. **定点数**: 使用 LayoutUnit 避免浮点精度问题
3. **布局算法**: 忠实实现 Chromium Blink 的布局逻辑
4. **可扩展性**: 模块化设计，易于添加新功能

参考 README.md 了解使用方法，参考源代码了解具体实现细节。
