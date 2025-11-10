//! MathML 根号布局算法
//!
//! 实现 <msqrt> 和 <mroot> 元素的布局

use crate::types::*;
use crate::fragment::*;
use crate::layout_utils::*;

/// MathML 根号布局算法
pub struct MathRadicalLayoutAlgorithm {
    pub font_size: f32,
    pub is_display_style: bool,
    pub base: Option<LayoutResult>,
    pub index: Option<LayoutResult>, // 根指数（仅用于 mroot）
}

impl MathRadicalLayoutAlgorithm {
    /// 创建新的根号布局算法实例
    pub fn new(font_size: f32, is_display_style: bool) -> Self {
        Self {
            font_size,
            is_display_style,
            base: None,
            index: None,
        }
    }

    /// 设置被开方数
    pub fn set_base(&mut self, base: LayoutResult) {
        self.base = Some(base);
    }

    /// 设置根指数
    pub fn set_index(&mut self, index: LayoutResult) {
        self.index = Some(index);
    }

    /// 执行布局
    pub fn layout(&self) -> LayoutResult {
        if self.base.is_none() {
            return LayoutResult::new(PhysicalFragment::new(
                LayoutUnit::zero(),
                LayoutUnit::zero(),
            ));
        }

        let base = self.base.as_ref().unwrap();
        let base_metrics = extract_child_metrics(base);

        // 获取根号参数
        let params = RadicalParameters::from_font(self.font_size, self.is_display_style);

        // 根号符号的近似宽度（简化处理）
        let radical_operator_inline_size = LayoutUnit::from_f32(self.font_size * 0.6);

        // 计算根号上方的间距
        let vertical_gap = params.vertical_gap;
        let rule_thickness = params.rule_thickness;
        let extra_ascender = params.extra_ascender;

        // 计算被开方数的上升高度
        let base_ascent = base_metrics.ascent + vertical_gap + rule_thickness + extra_ascender;

        // 计算总尺寸
        let mut total_inline_size = radical_operator_inline_size + base_metrics.inline_size;
        let mut inline_offset = radical_operator_inline_size;

        let mut max_ascent = base_ascent;
        let max_descent = base_metrics.descent;

        // 创建构建器
        let mut builder = BoxFragmentBuilder::new();

        // 如果有根指数
        if let Some(index) = &self.index {
            let index_metrics = extract_child_metrics(index);

            // 根指数在根号符号前面
            let kern_before = params.kern_before_degree;
            let kern_after = params.kern_after_degree;

            // 根指数缩小（简化处理：使用 0.6 倍）
            let index_inline_size = index_metrics.inline_size * 0.6;

            // 根指数位置（在根号符号的左上方）
            let index_inline_offset = kern_before;
            let index_block_offset = LayoutUnit::zero(); // 简化处理

            let index_offset = LogicalOffset::new(index_inline_offset, index_block_offset);
            builder.add_child(index.clone(), index_offset);

            // 更新偏移和总宽度
            inline_offset = inline_offset + index_inline_size + kern_before + kern_after;
            total_inline_size = total_inline_size + index_inline_size + kern_before + kern_after;

            max_ascent = max_ascent.max(index_metrics.ascent);
        }

        // 添加被开方数
        let base_offset = LogicalOffset::new(inline_offset, max_ascent - base_ascent);
        builder.add_child(base.clone(), base_offset);

        // 设置容器尺寸和基线
        builder.set_inline_size(total_inline_size);
        builder.set_block_size(max_ascent + max_descent);
        builder.set_baseline(max_ascent);

        builder.to_box_fragment()
    }

    /// 计算最小最大尺寸
    pub fn compute_min_max_sizes(&self) -> MinMaxSizesResult {
        let base_size = self
            .base
            .as_ref()
            .map(|b| b.inline_size())
            .unwrap_or(LayoutUnit::zero());

        let radical_operator_size = LayoutUnit::from_f32(self.font_size * 0.6);

        let mut total_size = radical_operator_size + base_size;

        if let Some(index) = &self.index {
            let index_size = index.inline_size() * 0.6;
            let params = RadicalParameters::from_font(self.font_size, self.is_display_style);
            total_size = total_size + index_size + params.kern_before_degree + params.kern_after_degree;
        }

        MinMaxSizesResult::new(total_size, total_size)
    }
}
