# 分数布局：为什么分子和分母不会重叠？

## 关键疑问

看起来分子向上偏移、分母向下偏移，它们之间的间距是如何保证的？会不会重叠？

## 核心机制：分数线作为"间隔器"

算法的精妙之处在于：**不是直接计算分子和分母之间的距离，而是分别保证它们到分数线的距离**。

### 坐标系统说明

首先要理解坐标系统：

```
                  ┌─────────┐
                  │    3    │  numerator
                  │         │
    ──────────────┼─────────┼────────  numerator baseline
                  │         │  numerator_descent
                  └─────────┘
                  ▲         ▲
                  │         │ numerator_gap (≥ gap_min)
                  │         ▼
─ ─ ─ ─ ─ ─ ─ ─ ─ ═══════════ ─ ─ ─ ─  fraction bar (at axis_height)
                  ▲
                  │ denominator_gap (≥ gap_min)
                  ▼
                  ┌─────────┐
                  │         │  denominator_ascent
    ──────────────┼─────────┼────────  denominator baseline
                  │    4    │
                  └─────────┘  denominator
────────────────────────────────────  container baseline (reference point)
```

### Shift 的真实含义

- **`numerator_shift`**: 从容器baseline到**分子baseline**的向上距离
- **`denominator_shift`**: 从容器baseline到**分母baseline**的向下距离

**关键公式**：

```
分子底部位置 = numerator_shift - numerator_descent  (向上为正)
分母顶部位置 = denominator_shift - denominator_ascent  (向下为正)
```

## 间距保证机制

### 步骤 1: 初始计算

```cpp
numerator_shift = max(
    numerator_min_shift_up,
    axis_height + rule_thickness/2 + numerator_gap_min + numerator_descent
);
```

**解析**：
- `axis_height + rule_thickness/2` = 分数线上边缘的位置
- `+ numerator_gap_min` = 要求的最小间距
- `+ numerator_descent` = 加上分子的descent，得到分子baseline的位置

这个公式**直接保证**了分子底部到分数线上边缘至少有 `numerator_gap_min` 的距离！

### 步骤 2: 验证间距

```cpp
LayoutUnit numerator_gap =
    (numerator_shift - numerator_descent) -  // 分子底部位置
    (axis_height + rule_thickness/2);        // 分数线上边缘位置

if (numerator_gap < numerator_gap_min) {
    numerator_shift += (numerator_gap_min - numerator_gap);
}
```

这是一个**双保险机制**：如果初始计算的间距不够，再增加偏移。

### 步骤 3: 分母同理

```cpp
denominator_shift = max(
    denominator_min_shift_down,
    axis_height + rule_thickness/2 + denominator_gap_min - denominator_ascent
);

LayoutUnit denominator_gap =
    (axis_height - rule_thickness/2) -       // 分数线下边缘位置
    (denominator_shift - denominator_ascent); // 分母顶部位置

if (denominator_gap < denominator_gap_min) {
    denominator_shift += (denominator_gap_min - denominator_gap);
}
```

## 数学证明：不会重叠

### 分子和分母之间的实际距离

```
总间距 = (分子底部到分数线) + 分数线厚度 + (分数线到分母顶部)
       = numerator_gap + rule_thickness + denominator_gap
       ≥ numerator_gap_min + rule_thickness + denominator_gap_min
```

### 具体数值示例

假设 display style，字体大小 16px：

```
numerator_gap_min = 0.8px     (x-height × 0.1)
denominator_gap_min = 0.8px
rule_thickness = 0.64px        (font-size × 0.04)

总间距 ≥ 0.8 + 0.64 + 0.8 = 2.24px
```

**结论**：分子和分母之间至少有 2.24px 的间距，不可能重叠！

## 可视化示例

### 场景：如果没有间距保证

```
     ┌─────┐
     │  3  │  分子
     └─────┘
     ═══════  ← 分数线（假设厚度为0）
     ┌─────┐
     │  4  │  分母
     └─────┘
```

如果只是简单地把分子放在上面、分母放在下面，它们可能会挨得很近，甚至重叠。

### 实际算法的效果

```
     ┌─────┐
     │  3  │  分子
     │     │
     └─────┘  ← 分子底部
        ↕ numerator_gap (≥ 0.8px)
     ═══════  ← 分数线 (0.64px thick)
        ↕ denominator_gap (≥ 0.8px)
     ┌─────┐  ← 分母顶部
     │     │
     │  4  │  分母
     └─────┘
```

算法**强制**在分子/分母和分数线之间留出间距。

## 为什么这样设计？

### 1. 独立控制

分别控制分子和分母的间距，可以：
- 对不同高度的分子/分母自适应
- 保持视觉平衡

### 2. 与数学轴对齐

分数线必须在数学轴上，这样才能与其他数学符号对齐：

```
a + b/c = d
    ═     ─  ← 分数线、等号、减号都在数学轴上
```

### 3. 处理极端情况

如果分子很高或分母很高：

```
     ┌───────────┐
     │  x² + y²  │  很高的分子
     │           │
     └───────────┘
        ↕ gap ≥ 0.8px (仍然保证)
     ═════════════
        ↕ gap ≥ 0.8px
     ┌─────┐
     │  2  │  普通分母
     └─────┘
```

算法会自动调整 `numerator_shift`，确保间距。

## 特殊情况：无分数线的堆叠式

对于无分数线的堆叠式（如二项式系数）：

```cpp
LayoutUnit gap = (numerator_shift - numerator_descent) -
                 (denominator_shift - denominator_ascent);

if (gap < gap_min) {
    LayoutUnit adjustment = (gap_min - gap) / 2;
    numerator_shift += adjustment;
    denominator_shift += adjustment;
}
```

这里**直接计算**分子底部到分母顶部的距离，如果不够就均分调整。

## 总结

### 重叠不可能的原因

1. ✅ **强制间距**：算法计算偏移时就包含了最小间距
2. ✅ **双重检查**：计算后还会验证间距是否足够
3. ✅ **分数线作为屏障**：分数线的存在本身就提供了物理间隔
4. ✅ **数学保证**：总间距 = gap_min (上) + rule_thickness + gap_min (下)

### 最小间距公式

```
最小总间距 = numerator_gap_min + rule_thickness + denominator_gap_min

对于 display style (16px字体):
= 0.8px + 0.64px + 0.8px = 2.24px

对于 inline style (16px字体):
= 0.4px + 0.64px + 0.4px = 1.44px
```

### 关键洞察

**算法的精髓不是"把分子和分母隔开"，而是"让它们都与分数线保持安全距离"。**

这种设计：
- 🎯 更符合数学排版的视觉习惯
- 🎯 与数学轴对齐机制完美结合
- 🎯 能处理各种尺寸的分子和分母
- 🎯 保证了排版的一致性和可读性

所以，分子和分母**绝对不会重叠**！这是算法设计的核心保证之一。
