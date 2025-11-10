//! MathML 脚本布局算法
//!
//! 实现 <msub>, <msup>, <msubsup>, <mmultiscripts> 元素的布局

use crate::types::*;
use crate::fragment::*;
use crate::layout_utils::*;

/// 上下标配对
#[derive(Debug, Clone)]
pub struct SubSupPair {
    pub sub: Option<usize>, // 子元素索引
    pub sup: Option<usize>, // 子元素索引
}

/// 垂直度量
#[derive(Debug, Clone)]
pub struct VerticalMetrics {
    pub sub_shift: LayoutUnit,
    pub sup_shift: LayoutUnit,
    pub ascent: LayoutUnit,
    pub descent: LayoutUnit,
}

/// MathML 脚本布局算法
pub struct MathScriptsLayoutAlgorithm {
    pub font_size: f32,
    pub children: Vec<LayoutResult>,
    pub element_type: MathMLElementType,
}

impl MathScriptsLayoutAlgorithm {
    /// 创建新的脚本布局算法实例
    pub fn new(font_size: f32, element_type: MathMLElementType) -> Self {
        Self {
            font_size,
            children: Vec::new(),
            element_type,
        }
    }

    /// 添加子元素布局结果
    pub fn add_child(&mut self, child: LayoutResult) {
        self.children.push(child);
    }

    /// 计算上下标的垂直度量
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
            // 仅下标
            (Some(sub), None) => {
                metrics.sub_shift = params
                    .subscript_shift_down
                    .max(base_metrics.descent + params.subscript_baseline_drop_min);
                metrics.descent = metrics.descent.max(metrics.sub_shift + sub.descent);
            }

            // 仅上标
            (None, Some(sup)) => {
                metrics.sup_shift = params
                    .superscript_shift_up
                    .max(base_metrics.ascent - params.superscript_baseline_drop_max);
                metrics.ascent = metrics.ascent.max(metrics.sup_shift + sup.ascent);
            }

            // 同时有上下标
            (Some(sub), Some(sup)) => {
                metrics.sub_shift = params
                    .subscript_shift_down
                    .max(base_metrics.descent + params.subscript_baseline_drop_min);
                metrics.sup_shift = params
                    .superscript_shift_up
                    .max(base_metrics.ascent - params.superscript_baseline_drop_max);

                // 计算间距
                let gap = (metrics.sub_shift - sub.ascent) - (sup.descent - metrics.sup_shift);

                // 确保最小间距
                if gap < params.sub_superscript_gap_min {
                    let adjustment = params.sub_superscript_gap_min - gap;

                    // 优先向上推上标
                    let sup_adjustment = adjustment.min(
                        params.superscript_bottom_min + sup.descent - metrics.sup_shift,
                    );
                    metrics.sup_shift = metrics.sup_shift + sup_adjustment;

                    // 如果还不够，向下推下标
                    let remaining = adjustment - sup_adjustment;
                    if remaining > LayoutUnit::zero() {
                        metrics.sub_shift = metrics.sub_shift + remaining;
                    }
                }

                metrics.ascent = metrics.ascent.max(metrics.sup_shift + sup.ascent);
                metrics.descent = metrics.descent.max(metrics.sub_shift + sub.descent);
            }

            // 没有上下标
            (None, None) => {}
        }

        metrics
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

        // 基础元素（第一个子元素）
        let base_metrics = extract_child_metrics(&self.children[0]);
        let mut current_inline_offset = base_metrics.inline_size;

        // 获取脚本后间距
        let space_after = get_math_constant(self.font_size, MathConstants::SpaceAfterScript)
            .unwrap_or(LayoutUnit::zero());

        let mut max_ascent = base_metrics.ascent;
        let mut max_descent = base_metrics.descent;

        // 处理脚本
        match self.element_type {
            MathMLElementType::MSub if self.children.len() >= 2 => {
                // 下标
                let sub_metrics = extract_child_metrics(&self.children[1]);
                let vertical = self.get_vertical_metrics(&base_metrics, Some(&sub_metrics), None);

                max_ascent = max_ascent.max(vertical.ascent);
                max_descent = max_descent.max(vertical.descent);

                // 添加下标
                let sub_offset = LogicalOffset::new(
                    current_inline_offset + base_metrics.italic_correction,
                    max_ascent + vertical.sub_shift - sub_metrics.ascent,
                );
                builder.add_child(self.children[1].clone(), sub_offset);

                current_inline_offset = current_inline_offset + sub_metrics.inline_size + space_after;
            }

            MathMLElementType::MSup if self.children.len() >= 2 => {
                // 上标
                let sup_metrics = extract_child_metrics(&self.children[1]);
                let vertical = self.get_vertical_metrics(&base_metrics, None, Some(&sup_metrics));

                max_ascent = max_ascent.max(vertical.ascent);
                max_descent = max_descent.max(vertical.descent);

                // 添加上标
                let sup_offset = LogicalOffset::new(
                    current_inline_offset,
                    max_ascent - vertical.sup_shift - sup_metrics.ascent,
                );
                builder.add_child(self.children[1].clone(), sup_offset);

                current_inline_offset = current_inline_offset + sup_metrics.inline_size + space_after;
            }

            MathMLElementType::MSubSup if self.children.len() >= 3 => {
                // 上下标
                let sub_metrics = extract_child_metrics(&self.children[1]);
                let sup_metrics = extract_child_metrics(&self.children[2]);
                let vertical =
                    self.get_vertical_metrics(&base_metrics, Some(&sub_metrics), Some(&sup_metrics));

                max_ascent = max_ascent.max(vertical.ascent);
                max_descent = max_descent.max(vertical.descent);

                // 添加下标
                let sub_offset = LogicalOffset::new(
                    current_inline_offset + base_metrics.italic_correction,
                    max_ascent + vertical.sub_shift - sub_metrics.ascent,
                );
                builder.add_child(self.children[1].clone(), sub_offset);

                // 添加上标
                let sup_offset = LogicalOffset::new(
                    current_inline_offset,
                    max_ascent - vertical.sup_shift - sup_metrics.ascent,
                );
                builder.add_child(self.children[2].clone(), sup_offset);

                let max_script_inline = sub_metrics.inline_size.max(sup_metrics.inline_size);
                current_inline_offset = current_inline_offset + max_script_inline + space_after;
            }

            _ => {
                // 其他情况暂不处理
            }
        }

        // 添加基础元素
        let base_offset = LogicalOffset::new(LayoutUnit::zero(), max_ascent - base_metrics.ascent);
        builder.add_child(self.children[0].clone(), base_offset);

        // 设置容器尺寸
        builder.set_inline_size(current_inline_offset);
        builder.set_block_size(max_ascent + max_descent);
        builder.set_baseline(max_ascent);

        builder.to_box_fragment()
    }

    /// 计算最小最大尺寸
    pub fn compute_min_max_sizes(&self) -> MinMaxSizesResult {
        if self.children.is_empty() {
            return MinMaxSizesResult::default();
        }

        let base_size = self.children[0].inline_size();
        let mut total_size = base_size;

        let space_after = get_math_constant(self.font_size, MathConstants::SpaceAfterScript)
            .unwrap_or(LayoutUnit::zero());

        // 添加脚本尺寸
        for i in 1..self.children.len() {
            total_size = total_size + self.children[i].inline_size() + space_after;
        }

        MinMaxSizesResult::new(total_size, total_size)
    }
}
