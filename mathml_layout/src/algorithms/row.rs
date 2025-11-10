//! MathML 行布局算法
//!
//! 实现 <mrow> 元素的布局

use crate::types::*;
use crate::fragment::*;
use crate::layout_utils::*;

/// MathML 行布局算法
pub struct MathRowLayoutAlgorithm {
    pub font_size: f32,
    pub children: Vec<LayoutResult>,
}

impl MathRowLayoutAlgorithm {
    /// 创建新的行布局算法实例
    pub fn new(font_size: f32) -> Self {
        Self {
            font_size,
            children: Vec::new(),
        }
    }

    /// 添加子元素布局结果
    pub fn add_child(&mut self, child: LayoutResult) {
        self.children.push(child);
    }

    /// 执行布局
    pub fn layout(&self) -> LayoutResult {
        if self.children.is_empty() {
            return LayoutResult::new(PhysicalFragment::new(
                LayoutUnit::zero(),
                LayoutUnit::zero(),
            ));
        }

        let mut builder = BoxFragmentBuilder::new();

        let mut current_inline_offset = LayoutUnit::zero();
        let mut max_ascent = LayoutUnit::zero();
        let mut max_descent = LayoutUnit::zero();

        // 第一遍：计算最大上升和下降
        for child in &self.children {
            let metrics = extract_child_metrics(child);
            max_ascent = max_ascent.max(metrics.ascent);
            max_descent = max_descent.max(metrics.descent);
        }

        // 第二遍：定位子元素
        for child in &self.children {
            let metrics = extract_child_metrics(child);

            // 基线对齐
            let block_offset = max_ascent - metrics.ascent;
            let offset = LogicalOffset::new(current_inline_offset, block_offset);

            builder.add_child(child.clone(), offset);

            // 更新内联偏移
            current_inline_offset = current_inline_offset + metrics.inline_size;

            // 添加子元素之间的间距（简化处理）
            let spacing = LayoutUnit::from_f32(self.font_size * 0.05);
            current_inline_offset = current_inline_offset + spacing;
        }

        // 移除最后一个间距
        if !self.children.is_empty() {
            let spacing = LayoutUnit::from_f32(self.font_size * 0.05);
            current_inline_offset = current_inline_offset - spacing;
        }

        // 设置容器尺寸和基线
        builder.set_inline_size(current_inline_offset);
        builder.set_block_size(max_ascent + max_descent);
        builder.set_baseline(max_ascent);

        builder.to_box_fragment()
    }

    /// 计算最小最大尺寸
    pub fn compute_min_max_sizes(&self) -> MinMaxSizesResult {
        let mut total_size = LayoutUnit::zero();
        let spacing = LayoutUnit::from_f32(self.font_size * 0.05);

        for (i, child) in self.children.iter().enumerate() {
            total_size = total_size + child.inline_size();

            // 添加间距（最后一个除外）
            if i < self.children.len() - 1 {
                total_size = total_size + spacing;
            }
        }

        MinMaxSizesResult::new(total_size, total_size)
    }
}
