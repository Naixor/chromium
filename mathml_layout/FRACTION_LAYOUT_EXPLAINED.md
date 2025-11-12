# Chromium 分数布局算法详解

## 📚 目录

1. [概述](#概述)
2. [核心概念](#核心概念)
3. [数据结构](#数据结构)
4. [布局流程](#布局流程)
5. [关键算法](#关键算法)
6. [代码实现](#代码实现)
7. [示例说明](#示例说明)

## 概述

Chromium Blink 引擎中的 `MathFractionLayoutAlgorithm` 负责实现 MathML 分数元素 `<mfrac>` 的布局。这个算法遵循 W3C MathML Core 规范，支持两种布局模式：

1. **带分数线的分数** (有 fraction bar)
2. **堆叠式分数** (无 fraction bar，类似二项式系数)

---

## 核心概念

### 1. 数学轴 (Math Axis)

数学轴是排版数学公式的基准线，通常位于 x-height 的一半高度。分数线总是绘制在数学轴上。

```
     ┌─────────┐
     │    3    │  ← 分子 (numerator)
     ├─────────┤  ← 分数线 (fraction bar) 位于数学轴
     │    4    │  ← 分母 (denominator)
     └─────────┘
─────────────────  ← 基线 (baseline)
```

### 2. Ascent 和 Descent

- **Ascent**: 元素基线以上的高度
- **Descent**: 元素基线以下的高度

```
     ┌─────┐  ↑
     │     │  │ ascent
     │  a  │  │
─────┴─────┘──┴─── baseline
           │
           │ descent
           ↓
```

### 3. Display Style vs. Inline Style

- **Display Style** (`math-style: normal`): 用于独立显示的公式，间距更大
- **Inline Style** (`math-style: compact`): 用于行内公式，间距更紧凑

---

## 数据结构

### 1. FractionParameters (带分数线)

用于有分数线的分数布局参数：

```cpp
struct FractionParameters {
  LayoutUnit numerator_gap_min;           // 分数线到分子的最小间距
  LayoutUnit denominator_gap_min;         // 分数线到分母的最小间距
  LayoutUnit numerator_min_shift_up;      // 分子向上的最小偏移
  LayoutUnit denominator_min_shift_down;  // 分母向下的最小偏移
  LayoutUnit rule_thickness;              // 分数线的粗细
};
```

**参数说明**：

| 参数 | OpenType MATH 常量 | Display Style 回退值 | Inline Style 回退值 |
|------|-------------------|---------------------|---------------------|
| `numerator_gap_min` | `FractionNumGapMin` | x-height × 0.1 | x-height × 0.05 |
| `denominator_gap_min` | `FractionDenomGapMin` | x-height × 0.1 | x-height × 0.05 |
| `numerator_min_shift_up` | `FractionNumeratorShiftUp` | x-height × 0.9 | x-height × 0.7 |
| `denominator_min_shift_down` | `FractionDenominatorShiftDown` | x-height × 0.9 | x-height × 0.7 |
| `rule_thickness` | `FractionRuleThickness` | font-size × 0.04 | font-size × 0.04 |

### 2. FractionStackParameters (无分数线)

用于堆叠式（无分数线）的分数布局参数：

```cpp
struct FractionStackParameters {
  LayoutUnit gap_min;            // 分子和分母之间的最小间距
  LayoutUnit top_shift_up;       // 顶部（分子）向上的偏移
  LayoutUnit bottom_shift_down;  // 底部（分母）向下的偏移
};
```

---

## 布局流程

### 整体流程图

```
开始 Layout()
    ↓
1. 收集子元素
   - GatherChildren()
   - 获取分子 (numerator)
   - 获取分母 (denominator)
    ↓
2. 创建约束空间
   - 为分子创建 ConstraintSpace
   - 为分母创建 ConstraintSpace
    ↓
3. 布局子元素
   - numerator.Layout()
   - denominator.Layout()
    ↓
4. 提取度量信息
   - 分子的 ascent、descent、inline_size
   - 分母的 ascent、descent、inline_size
    ↓
5. 计算偏移量
   ├─ 有分数线？
   │   ├─ Yes → 使用 FractionParameters
   │   │         计算相对于数学轴的偏移
   │   └─ No  → 使用 FractionStackParameters
   │             计算堆叠式偏移
    ↓
6. 调整间距
   - 确保分数线到分子/分母的间距 >= gap_min
    ↓
7. 计算容器尺寸
   - inline_size = max(分子宽度, 分母宽度)
   - ascent = numerator_shift + numerator_ascent
   - descent = denominator_shift + denominator_descent
    ↓
8. 定位子元素
   - 分子: 水平居中，垂直向上偏移
   - 分母: 水平居中，垂直向下偏移
    ↓
9. 生成布局结果
   - 设置 baseline
   - 设置容器尺寸
   - 添加子元素
    ↓
返回 LayoutResult
```

---

## 关键算法

### 算法 1: 带分数线的布局

#### 步骤 1: 获取数学轴高度

```cpp
LayoutUnit axis_height = MathAxisHeight(Style());
```

通常：`axis_height = x-height / 2`

#### 步骤 2: 计算初始偏移

```cpp
// 分子向上偏移 (从基线到分子底部的距离)
LayoutUnit numerator_shift =
    std::max(parameters.numerator_min_shift_up,
             axis_height + parameters.rule_thickness / 2 +
             parameters.numerator_gap_min + numerator_descent);

// 分母向下偏移 (从基线到分母顶部的距离)
LayoutUnit denominator_shift =
    std::max(parameters.denominator_min_shift_down,
             axis_height + parameters.rule_thickness / 2 +
             parameters.denominator_gap_min - denominator_ascent);
```

**图示**：

```
                  ┌─────────┐
                  │    3    │  numerator
                  │         │
    ─ ─ ─ ─ ─ ─ ─ ┴─────────┴ ─ ─ ─ ─  numerator_bottom
                  ▲         ▲
                  │         │ numerator_descent
                  │         ▼
                  │  ═══════  ← 分数线 (在 axis_height)
                  │         ▲
                  │         │ denominator_ascent
     numerator_   │         ▼
     shift        ┌─────────┐
                  │    4    │  denominator
    ──────────────┴─────────┴──────────  baseline
```

#### 步骤 3: 计算分数线到分子/分母的间距

```cpp
// 分数线顶部到分子底部的间距
LayoutUnit numerator_gap =
    numerator_shift - numerator_descent -
    (axis_height + parameters.rule_thickness / 2);

// 分数线底部到分母顶部的间距
LayoutUnit denominator_gap =
    (axis_height - parameters.rule_thickness / 2) -
    (denominator_shift - denominator_ascent);
```

#### 步骤 4: 调整间距（如果间距不足）

```cpp
// 如果分子间距太小，增加分子偏移
if (numerator_gap < parameters.numerator_gap_min) {
    numerator_shift += (parameters.numerator_gap_min - numerator_gap);
}

// 如果分母间距太小，增加分母偏移
if (denominator_gap < parameters.denominator_gap_min) {
    denominator_shift += (parameters.denominator_gap_min - denominator_gap);
}
```

#### 步骤 5: 计算容器尺寸

```cpp
// 容器的上升高度（从基线到顶部）
LayoutUnit ascent = numerator_shift + numerator_ascent;

// 容器的下降高度（从基线到底部）
LayoutUnit descent = denominator_shift + denominator_descent;

// 容器总高度
LayoutUnit block_size = ascent + descent;

// 容器宽度（取分子分母的最大值）
LayoutUnit inline_size = std::max(numerator_inline_size,
                                   denominator_inline_size);
```

---

### 算法 2: 无分数线的布局（堆叠式）

无分数线的分数类似二项式系数：

```
  ⎛ n ⎞
  ⎝ k ⎠
```

#### 步骤 1: 计算初始偏移

```cpp
LayoutUnit numerator_shift = parameters.top_shift_up;
LayoutUnit denominator_shift = parameters.bottom_shift_down;
```

#### 步骤 2: 计算实际间距

```cpp
// 分子底部到分母顶部的间距
LayoutUnit gap = (numerator_shift - numerator_descent) -
                 (denominator_shift - denominator_ascent);
```

#### 步骤 3: 调整间距（均分不足部分）

```cpp
if (gap < parameters.gap_min) {
    LayoutUnit adjustment = (parameters.gap_min - gap) / 2;

    // 向上推分子
    numerator_shift += adjustment;

    // 向下推分母
    denominator_shift += adjustment;
}
```

**关键差异**：
- 有分数线时，优先调整一方的偏移
- 无分数线时，均分调整量到两边

---

## 代码实现

### 核心 Layout() 函数简化版

```cpp
const LayoutResult* MathFractionLayoutAlgorithm::Layout() {
  // 1. 收集子元素
  BlockNode numerator = GetNumerator();
  BlockNode denominator = GetDenominator();

  // 2. 布局子元素
  LayoutResult numerator_result = numerator.Layout(constraint_space);
  LayoutResult denominator_result = denominator.Layout(constraint_space);

  // 3. 提取度量
  LayoutUnit numerator_ascent = numerator_result.Baseline();
  LayoutUnit numerator_descent = numerator_result.BlockSize() - numerator_ascent;
  LayoutUnit numerator_inline_size = numerator_result.InlineSize();

  LayoutUnit denominator_ascent = denominator_result.Baseline();
  LayoutUnit denominator_descent = denominator_result.BlockSize() - denominator_ascent;
  LayoutUnit denominator_inline_size = denominator_result.InlineSize();

  // 4. 计算偏移
  LayoutUnit numerator_shift, denominator_shift;

  if (HasFractionBar()) {
    // 带分数线的布局
    FractionParameters params = GetFractionParameters(Style());
    LayoutUnit axis_height = MathAxisHeight(Style());
    LayoutUnit half_rule = params.rule_thickness / 2;

    // 初始偏移
    numerator_shift = std::max(
        params.numerator_min_shift_up,
        axis_height + half_rule + params.numerator_gap_min + numerator_descent
    );

    denominator_shift = std::max(
        params.denominator_min_shift_down,
        axis_height + half_rule + params.denominator_gap_min - denominator_ascent
    );

    // 检查并调整间距
    LayoutUnit numerator_gap = numerator_shift - numerator_descent -
                               (axis_height + half_rule);
    if (numerator_gap < params.numerator_gap_min) {
      numerator_shift += (params.numerator_gap_min - numerator_gap);
    }

    LayoutUnit denominator_gap = (axis_height - half_rule) -
                                 (denominator_shift - denominator_ascent);
    if (denominator_gap < params.denominator_gap_min) {
      denominator_shift += (params.denominator_gap_min - denominator_gap);
    }
  } else {
    // 无分数线的堆叠式布局
    FractionStackParameters params = GetFractionStackParameters(Style());

    numerator_shift = params.top_shift_up;
    denominator_shift = params.bottom_shift_down;

    LayoutUnit gap = (numerator_shift - numerator_descent) -
                     (denominator_shift - denominator_ascent);

    if (gap < params.gap_min) {
      LayoutUnit adjustment = (params.gap_min - gap) / 2;
      numerator_shift += adjustment;
      denominator_shift += adjustment;
    }
  }

  // 5. 计算容器尺寸
  LayoutUnit ascent = numerator_shift + numerator_ascent;
  LayoutUnit descent = denominator_shift + denominator_descent;
  LayoutUnit inline_size = std::max(numerator_inline_size,
                                     denominator_inline_size);

  // 6. 定位子元素（居中对齐）
  LayoutUnit numerator_inline_offset =
      (inline_size - numerator_inline_size) / 2;
  LayoutUnit numerator_block_offset =
      ascent - numerator_shift - numerator_ascent;

  LayoutUnit denominator_inline_offset =
      (inline_size - denominator_inline_size) / 2;
  LayoutUnit denominator_block_offset =
      ascent + denominator_shift - denominator_ascent;

  // 7. 构建布局结果
  BoxFragmentBuilder builder;
  builder.SetInlineSize(inline_size);
  builder.SetBlockSize(ascent + descent);
  builder.SetBaseline(ascent);

  builder.AddChild(numerator_result,
                   LogicalOffset(numerator_inline_offset,
                                numerator_block_offset));
  builder.AddChild(denominator_result,
                   LogicalOffset(denominator_inline_offset,
                                denominator_block_offset));

  return builder.ToBoxFragment();
}
```

---

## 示例说明

### 示例 1: Display Style 分数 3/4

假设：
- 字体大小 = 16px
- x-height = 8px
- 分子 "3": inline_size = 10px, ascent = 12px, descent = 4px
- 分母 "4": inline_size = 12px, ascent = 14px, descent = 2px

#### 步骤 1: 获取参数

```
axis_height = 4px (x-height / 2)
rule_thickness = 0.64px (16px × 0.04)
half_rule = 0.32px

numerator_gap_min = 0.8px (x-height × 0.1)
denominator_gap_min = 0.8px
numerator_min_shift_up = 7.2px (x-height × 0.9)
denominator_min_shift_down = 7.2px
```

#### 步骤 2: 计算初始偏移

```
numerator_shift = max(7.2, 4 + 0.32 + 0.8 + 4) = max(7.2, 9.12) = 9.12px
denominator_shift = max(7.2, 4 + 0.32 + 0.8 - 14) = max(7.2, -8.88) = 7.2px
```

#### 步骤 3: 检查间距

```
numerator_gap = 9.12 - 4 - (4 + 0.32) = 0.8px ✓ (满足 gap_min)
denominator_gap = (4 - 0.32) - (7.2 - 14) = 10.48px ✓ (满足 gap_min)
```

#### 步骤 4: 计算容器尺寸

```
ascent = 9.12 + 12 = 21.12px
descent = 7.2 + 2 = 9.2px
block_size = 30.32px
inline_size = max(10, 12) = 12px
```

#### 步骤 5: 定位子元素

```
分子:
  inline_offset = (12 - 10) / 2 = 1px
  block_offset = 21.12 - 9.12 - 12 = 0px

分母:
  inline_offset = (12 - 12) / 2 = 0px
  block_offset = 21.12 + 7.2 - 14 = 14.32px
```

#### 最终布局

```
┌────────────┐  ← top (0px)
│            │
│     3      │  ← 分子 (block_offset = 0px)
│            │
├────────────┤  ← 分数线 (约在 4.8px)
│            │
│     4      │  ← 分母 (block_offset = 14.32px)
│            │
└────────────┘  ← bottom (30.32px)
      ↑
   baseline (21.12px)
```

---

### 示例 2: 无分数线堆叠式 (n 选 k)

假设相同的字体参数，参数为：

```
gap_min = 1px
top_shift_up = 5px
bottom_shift_down = 5px
```

#### 计算过程

```
初始:
numerator_shift = 5px
denominator_shift = 5px

gap = (5 - 4) - (5 - 14) = 1 + 9 = 10px ✓ (满足 gap_min)

最终:
ascent = 5 + 12 = 17px
descent = 5 + 2 = 7px
block_size = 24px
```

---

## 关键点总结

### 1. 为什么要用数学轴？

数学轴确保：
- 分数线在视觉上与其他数学符号（如等号、加号）对齐
- 分数在不同字体下保持一致的视觉效果

### 2. 为什么需要最小间距？

确保可读性：
- 分子/分母不会太靠近分数线
- 堆叠式分数的两部分不会粘在一起

### 3. Display Style vs. Inline Style 的差异

| 方面 | Display Style | Inline Style |
|------|--------------|--------------|
| 间距 | 更大 (gap × 2) | 更小 |
| 偏移 | 更大 (shift × 1.3) | 更小 |
| 用途 | 独立公式 | 行内公式 |
| 示例 | $$ \frac{a}{b} $$ | $\frac{a}{b}$ |

### 4. 关键公式速查

```cpp
// 带分数线
ascent = numerator_shift + numerator_ascent
descent = denominator_shift + denominator_descent

// 分数线位置（相对于基线）
bar_position = axis_height

// 分子底部到分数线的距离
numerator_to_bar = numerator_shift - numerator_descent -
                   (axis_height + rule_thickness / 2)

// 分母顶部到分数线的距离
bar_to_denominator = (axis_height - rule_thickness / 2) -
                     (denominator_shift - denominator_ascent)
```

---

## 参考资料

1. [W3C MathML Core - Fraction Layout](https://w3c.github.io/mathml-core/#fractions-mfrac)
2. [OpenType MATH Table Specification](https://docs.microsoft.com/en-us/typography/opentype/spec/math)
3. [Chromium Source: math_fraction_layout_algorithm.cc](https://source.chromium.org/chromium/chromium/src/+/main:third_party/blink/renderer/core/layout/mathml/math_fraction_layout_algorithm.cc)

---

这个布局算法的精妙之处在于：
1. ✅ 基于数学轴确保视觉一致性
2. ✅ 灵活的间距调整机制
3. ✅ 支持 Display 和 Inline 两种模式
4. ✅ 完全符合 W3C 规范
5. ✅ 优雅地处理各种边界情况
