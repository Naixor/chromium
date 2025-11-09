// Rust 伪代码: MathML Scripts Layout Algorithm
// 基于 Chromium Blink 引擎的 math_scripts_layout_algorithm.cc
//
// 此文件实现了 MathML 脚本元素 (<msub>, <msup>, <msubsup>, <mmultiscripts>) 的布局算法
// 符合 W3C MathML Core 规范

use std::collections::Vec;

// ============================================================================
// 数据结构定义
// ============================================================================

/// OpenType MATH 表常量
#[derive(Debug, Clone, Copy)]
enum MathConstants {
    SpaceAfterScript,
    SubscriptShiftDown,
    SuperscriptShiftUp,
    SubscriptBaselineDropMin,
    SuperscriptBaselineDropMax,
    SubSuperscriptGapMin,
    SuperscriptBottomMin,
    SubscriptTopMax,
    // ... 其他 MATH 常量
}

/// 脚本元素的垂直布局参数
/// 这些参数来自 OpenType MATH 表，或基于字体度量的回退值
#[derive(Debug, Clone)]
struct ScriptsVerticalParameters {
    /// 下标向下偏移量
    subscript_shift_down: LayoutUnit,

    /// 上标向上偏移量
    superscript_shift_up: LayoutUnit,

    /// 下标基线下降最小值
    subscript_baseline_drop_min: LayoutUnit,

    /// 上标基线下降最大值
    superscript_baseline_drop_max: LayoutUnit,

    /// 上下标之间的最小间距
    sub_superscript_gap_min: LayoutUnit,

    /// 上标底部的最小位置（相对于基线）
    superscript_bottom_min: LayoutUnit,

    /// 下标顶部的最大位置（相对于基线）
    subscript_top_max: LayoutUnit,
}

/// 子元素及其度量信息
struct ChildAndMetrics {
    /// 布局结果
    result: Box<LayoutResult>,

    /// 节点引用
    node: BlockNode,

    /// 内联尺寸（宽度）
    inline_size: LayoutUnit,

    /// 上升高度（基线以上）
    ascent: LayoutUnit,

    /// 下降高度（基线以下）
    descent: LayoutUnit,

    /// 基础元素的斜体修正值
    base_italic_correction: LayoutUnit,

    /// 外边距
    margins: BoxStrut,
}

/// 上下标配对
struct SubSupPair {
    /// 下标节点（可选）
    sub: Option<BlockNode>,

    /// 上标节点（可选）
    sup: Option<BlockNode>,
}

/// 计算得到的垂直度量
struct VerticalMetrics {
    /// 下标垂直偏移
    sub_shift: LayoutUnit,

    /// 上标垂直偏移
    sup_shift: LayoutUnit,

    /// 总上升高度
    ascent: LayoutUnit,

    /// 总下降高度
    descent: LayoutUnit,

    /// 外边距
    margins: BoxStrut,
}

/// 收集的子元素信息
struct GatheredChildren {
    /// 基础元素（必需）
    base: Option<BlockNode>,

    /// 后置脚本配对（下标/上标）
    sub_sup_pairs: Vec<SubSupPair>,

    /// 前置脚本配对
    prescripts: Vec<SubSupPair>,
}

// ============================================================================
// 主要布局算法类
// ============================================================================

/// MathML 脚本布局算法
/// 处理 msub, msup, msubsup, mmultiscripts 等元素
struct MathScriptsLayoutAlgorithm {
    /// 布局算法参数
    params: LayoutAlgorithmParams,

    /// 当前节点
    node: BlockNode,

    /// 约束空间
    constraint_space: ConstraintSpace,

    /// 片段构建器
    builder: BoxFragmentBuilder,
}

impl MathScriptsLayoutAlgorithm {
    /// 构造函数
    fn new(params: LayoutAlgorithmParams) -> Self {
        Self {
            params,
            node: params.node.clone(),
            constraint_space: params.constraint_space.clone(),
            builder: BoxFragmentBuilder::new(params),
        }
    }

    // ========================================================================
    // 辅助函数
    // ========================================================================

    /// 检查节点是否是前置脚本分隔符 (<mprescripts/>)
    fn is_prescript_delimiter(block_node: &BlockNode) -> bool {
        if let Some(node) = block_node.get_dom_node() {
            if let Some(element) = node.as_mathml_element() {
                return element.has_tag_name("mprescripts");
            }
        }
        false
    }

    /// 获取脚本后的间距
    fn get_space_after_script(style: &ComputedStyle) -> LayoutUnit {
        // 尝试从 OpenType MATH 表获取
        if let Some(value) = get_math_constant(style, MathConstants::SpaceAfterScript) {
            LayoutUnit::from(value)
        } else {
            // 回退值：字体大小的 1/5
            LayoutUnit::from(style.font_size() / 5.0)
        }
    }

    /// 获取脚本的垂直布局参数
    fn get_scripts_vertical_parameters(style: &ComputedStyle) -> ScriptsVerticalParameters {
        let font_size = style.font_size();
        let x_height = style.x_height();

        ScriptsVerticalParameters {
            // 从 MATH 表获取，或使用基于字体度量的回退值
            subscript_shift_down: get_math_constant(style, MathConstants::SubscriptShiftDown)
                .unwrap_or(x_height * 0.3),

            superscript_shift_up: get_math_constant(style, MathConstants::SuperscriptShiftUp)
                .unwrap_or(x_height * 0.6),

            subscript_baseline_drop_min: get_math_constant(
                style,
                MathConstants::SubscriptBaselineDropMin
            ).unwrap_or(x_height * 0.2),

            superscript_baseline_drop_max: get_math_constant(
                style,
                MathConstants::SuperscriptBaselineDropMax
            ).unwrap_or(x_height * 0.4),

            sub_superscript_gap_min: get_math_constant(
                style,
                MathConstants::SubSuperscriptGapMin
            ).unwrap_or(x_height * 0.15),

            superscript_bottom_min: get_math_constant(
                style,
                MathConstants::SuperscriptBottomMin
            ).unwrap_or(x_height * 0.25),

            subscript_top_max: get_math_constant(
                style,
                MathConstants::SubscriptTopMax
            ).unwrap_or(-x_height * 0.25),
        }
    }

    // ========================================================================
    // 核心布局方法
    // ========================================================================

    /// 收集和组织子元素
    /// 将子节点分类为：基础元素、后置脚本对、前置脚本对
    fn gather_children(&self) -> GatheredChildren {
        let mut gathered = GatheredChildren {
            base: None,
            sub_sup_pairs: Vec::new(),
            prescripts: Vec::new(),
        };

        let mut children = self.node.children();

        // 第一个子元素是基础元素
        if let Some(first_child) = children.next() {
            gathered.base = Some(first_child);
        } else {
            // 没有子元素，返回空结果
            return gathered;
        }

        let is_multiscripts = self.node.is_mmultiscripts();
        let mut current_pair = SubSupPair { sub: None, sup: None };
        let mut in_prescripts = false;
        let mut expecting_sub = true; // 下一个是下标还是上标

        // 遍历剩余子元素
        for child in children {
            // 检查是否是前置脚本分隔符
            if Self::is_prescript_delimiter(&child) {
                // 完成当前配对
                if current_pair.sub.is_some() || current_pair.sup.is_some() {
                    gathered.sub_sup_pairs.push(current_pair);
                    current_pair = SubSupPair { sub: None, sup: None };
                }

                in_prescripts = true;
                expecting_sub = true;
                continue;
            }

            // 根据位置分配到下标或上标
            if is_multiscripts {
                if expecting_sub {
                    current_pair.sub = Some(child);
                    expecting_sub = false;
                } else {
                    current_pair.sup = Some(child);
                    expecting_sub = true;

                    // 配对完成
                    if in_prescripts {
                        gathered.prescripts.push(current_pair);
                    } else {
                        gathered.sub_sup_pairs.push(current_pair);
                    }
                    current_pair = SubSupPair { sub: None, sup: None };
                }
            } else {
                // 对于 msub, msup, msubsup
                if gathered.sub_sup_pairs.is_empty() {
                    current_pair.sub = Some(child.clone());
                    current_pair.sup = Some(child);
                    gathered.sub_sup_pairs.push(current_pair);
                    break;
                }
            }
        }

        // 处理最后一个未完成的配对
        if current_pair.sub.is_some() || current_pair.sup.is_some() {
            if in_prescripts {
                gathered.prescripts.push(current_pair);
            } else {
                gathered.sub_sup_pairs.push(current_pair);
            }
        }

        gathered
    }

    /// 执行布局并获取子元素度量
    fn layout_and_get_metrics(
        &self,
        child: &BlockNode,
        is_script: bool,
    ) -> ChildAndMetrics {
        // 为脚本元素创建合适的约束空间
        let constraint_space = if is_script {
            self.create_script_constraint_space()
        } else {
            self.constraint_space.clone()
        };

        // 执行子元素布局
        let result = child.layout(&constraint_space);

        // 提取度量信息
        let fragment = result.physical_fragment();
        let inline_size = fragment.inline_size();

        // 获取基线信息
        let baseline = fragment.baseline();
        let ascent = baseline.unwrap_or(fragment.block_size());
        let descent = fragment.block_size() - ascent;

        // 获取斜体修正（仅对基础元素）
        let base_italic_correction = if !is_script {
            self.get_italic_correction(child)
        } else {
            LayoutUnit::zero()
        };

        ChildAndMetrics {
            result: Box::new(result),
            node: child.clone(),
            inline_size,
            ascent,
            descent,
            base_italic_correction,
            margins: fragment.margins(),
        }
    }

    /// 计算垂直度量（上下标的偏移量）
    fn get_vertical_metrics(
        &self,
        base_metrics: &ChildAndMetrics,
        sub_metrics: Option<&ChildAndMetrics>,
        sup_metrics: Option<&ChildAndMetrics>,
    ) -> VerticalMetrics {
        let style = self.node.style();
        let params = Self::get_scripts_vertical_parameters(&style);

        let mut metrics = VerticalMetrics {
            sub_shift: LayoutUnit::zero(),
            sup_shift: LayoutUnit::zero(),
            ascent: base_metrics.ascent,
            descent: base_metrics.descent,
            margins: BoxStrut::default(),
        };

        // 根据 MathML Core 规范计算偏移
        // 参考: https://w3c.github.io/mathml-core/#base-with-subscript-and-superscript

        match (sub_metrics, sup_metrics) {
            // 仅下标
            (Some(sub), None) => {
                // 下标向下偏移
                metrics.sub_shift = params.subscript_shift_down.max(
                    base_metrics.descent + params.subscript_baseline_drop_min
                );

                // 更新总下降高度
                metrics.descent = metrics.descent.max(
                    metrics.sub_shift + sub.ascent
                );
            }

            // 仅上标
            (None, Some(sup)) => {
                // 上标向上偏移
                metrics.sup_shift = params.superscript_shift_up.max(
                    base_metrics.ascent - params.superscript_baseline_drop_max
                );

                // 更新总上升高度
                metrics.ascent = metrics.ascent.max(
                    metrics.sup_shift + sup.ascent
                );
            }

            // 同时有上下标
            (Some(sub), Some(sup)) => {
                // 初始偏移
                metrics.sub_shift = params.subscript_shift_down.max(
                    base_metrics.descent + params.subscript_baseline_drop_min
                );

                metrics.sup_shift = params.superscript_shift_up.max(
                    base_metrics.ascent - params.superscript_baseline_drop_max
                );

                // 计算上下标之间的间距
                let gap = (metrics.sub_shift - sub.ascent)
                        - (sup.descent - metrics.sup_shift);

                // 确保最小间距
                if gap < params.sub_superscript_gap_min {
                    let adjustment = params.sub_superscript_gap_min - gap;

                    // 优先向上推上标
                    let sup_adjustment = adjustment.min(
                        params.superscript_bottom_min + sup.descent - metrics.sup_shift
                    );
                    metrics.sup_shift += sup_adjustment;

                    // 如果还不够，向下推下标
                    let remaining = adjustment - sup_adjustment;
                    if remaining > LayoutUnit::zero() {
                        metrics.sub_shift += remaining;
                    }
                }

                // 更新总高度
                metrics.ascent = metrics.ascent.max(
                    metrics.sup_shift + sup.ascent
                );
                metrics.descent = metrics.descent.max(
                    metrics.sub_shift + sub.descent
                );
            }

            // 没有上下标
            (None, None) => {
                // 保持基础度量
            }
        }

        metrics
    }

    /// 主布局函数
    /// 执行完整的布局算法，定位所有子元素
    pub fn layout(&mut self) -> LayoutResult {
        // 1. 收集子元素
        let children = self.gather_children();

        if children.base.is_none() {
            // 没有基础元素，返回空布局
            return self.builder.to_box_fragment();
        }

        let base_node = children.base.unwrap();

        // 2. 布局基础元素
        let base_metrics = self.layout_and_get_metrics(&base_node, false);

        // 3. 处理后置脚本
        let mut current_inline_offset = base_metrics.inline_size;
        let mut max_ascent = base_metrics.ascent;
        let mut max_descent = base_metrics.descent;

        for pair in &children.sub_sup_pairs {
            // 布局下标和上标
            let sub_metrics = pair.sub.as_ref()
                .map(|node| self.layout_and_get_metrics(node, true));
            let sup_metrics = pair.sup.as_ref()
                .map(|node| self.layout_and_get_metrics(node, true));

            // 计算垂直度量
            let vertical = self.get_vertical_metrics(
                &base_metrics,
                sub_metrics.as_ref(),
                sup_metrics.as_ref(),
            );

            // 更新最大高度
            max_ascent = max_ascent.max(vertical.ascent);
            max_descent = max_descent.max(vertical.descent);

            // 定位下标
            if let Some(sub) = sub_metrics {
                let inline_offset = current_inline_offset
                                  + base_metrics.base_italic_correction;
                let block_offset = max_ascent + vertical.sub_shift - sub.ascent;

                self.builder.add_child(
                    sub.result,
                    LogicalOffset::new(inline_offset, block_offset),
                );

                current_inline_offset = current_inline_offset.max(
                    inline_offset + sub.inline_size
                );
            }

            // 定位上标
            if let Some(sup) = sup_metrics {
                let inline_offset = current_inline_offset;
                let block_offset = max_ascent - vertical.sup_shift - sup.ascent;

                self.builder.add_child(
                    sup.result,
                    LogicalOffset::new(inline_offset, block_offset),
                );

                current_inline_offset = current_inline_offset.max(
                    inline_offset + sup.inline_size
                );
            }

            // 添加脚本后间距
            current_inline_offset += Self::get_space_after_script(
                self.node.style()
            );
        }

        // 4. 处理前置脚本（从右到左布局）
        let mut prescript_inline_offset = LayoutUnit::zero();

        for pair in children.prescripts.iter().rev() {
            let sub_metrics = pair.sub.as_ref()
                .map(|node| self.layout_and_get_metrics(node, true));
            let sup_metrics = pair.sup.as_ref()
                .map(|node| self.layout_and_get_metrics(node, true));

            let vertical = self.get_vertical_metrics(
                &base_metrics,
                sub_metrics.as_ref(),
                sup_metrics.as_ref(),
            );

            max_ascent = max_ascent.max(vertical.ascent);
            max_descent = max_descent.max(vertical.descent);

            // 计算这对脚本的最大宽度
            let mut pair_width = LayoutUnit::zero();

            if let Some(sub) = &sub_metrics {
                pair_width = pair_width.max(sub.inline_size);
            }
            if let Some(sup) = &sup_metrics {
                pair_width = pair_width.max(sup.inline_size);
            }

            prescript_inline_offset -= pair_width;

            // 定位前置下标
            if let Some(sub) = sub_metrics {
                let block_offset = max_ascent + vertical.sub_shift - sub.ascent;

                self.builder.add_child(
                    sub.result,
                    LogicalOffset::new(prescript_inline_offset, block_offset),
                );
            }

            // 定位前置上标
            if let Some(sup) = sup_metrics {
                let block_offset = max_ascent - vertical.sup_shift - sup.ascent;

                self.builder.add_child(
                    sup.result,
                    LogicalOffset::new(prescript_inline_offset, block_offset),
                );
            }

            prescript_inline_offset -= Self::get_space_after_script(
                self.node.style()
            );
        }

        // 5. 定位基础元素（考虑前置脚本）
        let base_inline_offset = if prescript_inline_offset < LayoutUnit::zero() {
            -prescript_inline_offset
        } else {
            LayoutUnit::zero()
        };

        let base_block_offset = max_ascent - base_metrics.ascent;

        self.builder.add_child(
            base_metrics.result,
            LogicalOffset::new(base_inline_offset, base_block_offset),
        );

        // 6. 设置容器尺寸
        let total_inline_size = base_inline_offset
                              + current_inline_offset;
        let total_block_size = max_ascent + max_descent;

        self.builder.set_inline_size(total_inline_size);
        self.builder.set_block_size(total_block_size);
        self.builder.set_baseline(max_ascent);

        // 返回布局结果
        self.builder.to_box_fragment()
    }

    /// 计算最小/最大尺寸（用于内在尺寸计算）
    pub fn compute_min_max_sizes(
        &self,
        input: &MinMaxSizesFloatInput,
    ) -> MinMaxSizesResult {
        let children = self.gather_children();

        if children.base.is_none() {
            return MinMaxSizesResult::default();
        }

        let base_node = children.base.unwrap();
        let mut result = base_node.compute_min_max_sizes(input);

        let space_after = Self::get_space_after_script(self.node.style());

        // 添加后置脚本的尺寸
        for pair in &children.sub_sup_pairs {
            let mut max_script_size = LayoutUnit::zero();

            if let Some(sub_node) = &pair.sub {
                let sub_sizes = sub_node.compute_min_max_sizes(input);
                max_script_size = max_script_size.max(sub_sizes.max_size);
            }

            if let Some(sup_node) = &pair.sup {
                let sup_sizes = sup_node.compute_min_max_sizes(input);
                max_script_size = max_script_size.max(sup_sizes.max_size);
            }

            result.max_size += max_script_size + space_after;
        }

        // 添加前置脚本的尺寸
        for pair in &children.prescripts {
            let mut max_script_size = LayoutUnit::zero();

            if let Some(sub_node) = &pair.sub {
                let sub_sizes = sub_node.compute_min_max_sizes(input);
                max_script_size = max_script_size.max(sub_sizes.max_size);
            }

            if let Some(sup_node) = &pair.sup {
                let sup_sizes = sup_node.compute_min_max_sizes(input);
                max_script_size = max_script_size.max(sup_sizes.max_size);
            }

            result.max_size += max_script_size + space_after;
        }

        result
    }

    // ========================================================================
    // 辅助方法
    // ========================================================================

    /// 创建脚本元素的约束空间
    fn create_script_constraint_space(&self) -> ConstraintSpace {
        // 脚本元素通常使用较小的字体
        let mut space = self.constraint_space.clone();
        space.set_is_in_math_script_context(true);
        space
    }

    /// 获取基础元素的斜体修正值
    fn get_italic_correction(&self, node: &BlockNode) -> LayoutUnit {
        // 从 OpenType MATH 表获取斜体修正
        // 用于调整下标的水平位置
        if let Some(correction) = node.get_math_italic_correction() {
            LayoutUnit::from(correction)
        } else {
            LayoutUnit::zero()
        }
    }
}

// ============================================================================
// 类型定义（用于伪代码完整性）
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct LayoutUnit(i32);

impl LayoutUnit {
    fn zero() -> Self { Self(0) }
    fn from(value: f32) -> Self { Self((value * 64.0) as i32) }
    fn max(self, other: Self) -> Self { Self(self.0.max(other.0)) }
    fn min(self, other: Self) -> Self { Self(self.0.min(other.0)) }
}

impl std::ops::Add for LayoutUnit {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { Self(self.0 + rhs.0) }
}

impl std::ops::Sub for LayoutUnit {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self { Self(self.0 - rhs.0) }
}

impl std::ops::AddAssign for LayoutUnit {
    fn add_assign(&mut self, rhs: Self) { self.0 += rhs.0; }
}

impl std::ops::SubAssign for LayoutUnit {
    fn sub_assign(&mut self, rhs: Self) { self.0 -= rhs.0; }
}

impl PartialOrd<i32> for LayoutUnit {
    fn partial_cmp(&self, other: &i32) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other)
    }
}

#[derive(Debug, Clone, Default)]
struct BoxStrut {
    top: LayoutUnit,
    right: LayoutUnit,
    bottom: LayoutUnit,
    left: LayoutUnit,
}

struct BlockNode;
struct LayoutResult;
struct ConstraintSpace;
struct BoxFragmentBuilder;
struct LayoutAlgorithmParams {
    node: BlockNode,
    constraint_space: ConstraintSpace,
}

struct ComputedStyle;
struct LogicalOffset {
    inline_offset: LayoutUnit,
    block_offset: LayoutUnit,
}

impl LogicalOffset {
    fn new(inline_offset: LayoutUnit, block_offset: LayoutUnit) -> Self {
        Self { inline_offset, block_offset }
    }
}

#[derive(Default)]
struct MinMaxSizesResult {
    min_size: LayoutUnit,
    max_size: LayoutUnit,
}

struct MinMaxSizesFloatInput;

// 辅助函数声明
fn get_math_constant(style: &ComputedStyle, constant: MathConstants) -> Option<f32> {
    // 从 OpenType MATH 表查询常量
    None
}

// ============================================================================
// 使用示例
// ============================================================================

fn example_usage() {
    // 创建布局算法实例
    let params = LayoutAlgorithmParams {
        node: BlockNode,
        constraint_space: ConstraintSpace,
    };

    let mut algorithm = MathScriptsLayoutAlgorithm::new(params);

    // 执行布局
    let result = algorithm.layout();

    // 或计算内在尺寸
    let input = MinMaxSizesFloatInput;
    let sizes = algorithm.compute_min_max_sizes(&input);
}
