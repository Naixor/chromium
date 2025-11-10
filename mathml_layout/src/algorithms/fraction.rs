//! MathML 分数布局算法
//!
//! 实现 <mfrac> 元素的布局

use crate::types::*;
use crate::fragment::*;
use crate::layout_utils::*;

/// MathML 分数布局算法
pub struct MathFractionLayoutAlgorithm {
    pub font_size: f32,
    pub is_display_style: bool,
    pub numerator: Option<LayoutResult>,
    pub denominator: Option<LayoutResult>,
}

impl MathFractionLayoutAlgorithm {
    /// 创建新的分数布局算法实例
    pub fn new(font_size: f32, is_display_style: bool) -> Self {
        Self {
            font_size,
            is_display_style,
            numerator: None,
            denominator: None,
        }
    }

    /// 设置分子
    pub fn set_numerator(&mut self, numerator: LayoutResult) {
        self.numerator = Some(numerator);
    }

    /// 设置分母
    pub fn set_denominator(&mut self, denominator: LayoutResult) {
        self.denominator = Some(denominator);
    }

    /// 执行布局
    pub fn layout(&self) -> LayoutResult {
        if self.numerator.is_none() || self.denominator.is_none() {
            return LayoutResult::new(PhysicalFragment::new(
                LayoutUnit::zero(),
                LayoutUnit::zero(),
            ));
        }

        let numerator = self.numerator.as_ref().unwrap();
        let denominator = self.denominator.as_ref().unwrap();

        let numerator_metrics = extract_child_metrics(numerator);
        let denominator_metrics = extract_child_metrics(denominator);

        // 获取分数参数
        let params = FractionParameters::from_font(self.font_size, self.is_display_style);

        // 获取轴高度（分数线的位置）
        let axis_height = get_math_constant(self.font_size, MathConstants::AxisHeight)
            .unwrap_or(LayoutUnit::zero());

        // 计算分数线上下的间距
        let half_rule_thickness = params.rule_thickness / 2.0;

        // 分子向上移动的距离
        let mut numerator_shift = params.numerator_shift_up;

        // 分母向下移动的距离
        let mut denominator_shift = params.denominator_shift_down;

        // 计算分数线上方的间距（从分数线到分子底部）
        let numerator_gap = (numerator_shift - numerator_metrics.descent) - (axis_height + half_rule_thickness);

        // 如果间距太小，增加分子偏移
        if numerator_gap < params.numerator_gap_min {
            numerator_shift = numerator_shift + (params.numerator_gap_min - numerator_gap);
        }

        // 计算分数线下方的间距（从分数线到分母顶部）
        let denominator_gap = (axis_height - half_rule_thickness) - (denominator_shift - denominator_metrics.ascent);

        // 如果间距太小，增加分母偏移
        if denominator_gap < params.denominator_gap_min {
            denominator_shift = denominator_shift + (params.denominator_gap_min - denominator_gap);
        }

        // 计算容器尺寸
        let inline_size = numerator_metrics.inline_size.max(denominator_metrics.inline_size);
        let ascent = numerator_shift + numerator_metrics.ascent;
        let descent = denominator_shift + denominator_metrics.descent;
        let block_size = ascent + descent;

        // 创建构建器
        let mut builder = BoxFragmentBuilder::new();

        // 居中分子
        let numerator_inline_offset = (inline_size - numerator_metrics.inline_size) / 2.0;
        let numerator_offset = LogicalOffset::new(
            numerator_inline_offset,
            ascent - numerator_shift - numerator_metrics.ascent,
        );
        builder.add_child(numerator.clone(), numerator_offset);

        // 居中分母
        let denominator_inline_offset = (inline_size - denominator_metrics.inline_size) / 2.0;
        let denominator_offset = LogicalOffset::new(
            denominator_inline_offset,
            ascent + denominator_shift - denominator_metrics.ascent,
        );
        builder.add_child(denominator.clone(), denominator_offset);

        // 设置容器尺寸和基线
        builder.set_inline_size(inline_size);
        builder.set_block_size(block_size);
        builder.set_baseline(ascent);

        builder.to_box_fragment()
    }

    /// 计算最小最大尺寸
    pub fn compute_min_max_sizes(&self) -> MinMaxSizesResult {
        let numerator_size = self
            .numerator
            .as_ref()
            .map(|n| n.inline_size())
            .unwrap_or(LayoutUnit::zero());

        let denominator_size = self
            .denominator
            .as_ref()
            .map(|d| d.inline_size())
            .unwrap_or(LayoutUnit::zero());

        let max_size = numerator_size.max(denominator_size);

        MinMaxSizesResult::new(max_size, max_size)
    }
}
