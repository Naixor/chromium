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
// FragmentBuilder 和 BoxFragmentBuilder 实现
// ============================================================================

/// 写入方向（用于国际化文本布局）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WritingMode {
    HorizontalTb,  // 水平从上到下
    VerticalRl,    // 垂直从右到左
    VerticalLr,    // 垂直从左到右
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Ltr,  // 从左到右
    Rtl,  // 从右到左
}

#[derive(Debug, Clone, Copy)]
struct WritingDirectionMode {
    writing_mode: WritingMode,
    direction: Direction,
}

/// 断点标记（用于分页/分栏）
#[derive(Debug, Clone)]
struct BreakToken {
    /// 是否是强制断点
    is_forced_break: bool,

    /// 已消耗的块尺寸
    consumed_block_size: LayoutUnit,

    /// 子元素的断点标记列表
    child_break_tokens: Vec<Box<BreakToken>>,
}

/// 基线类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BaselineType {
    /// 第一条基线（用于对齐）
    First,

    /// 最后一条基线
    Last,
}

/// Out-of-flow 定位元素候选
struct OutOfFlowPositionedCandidate {
    node: BlockNode,
    static_position: LogicalOffset,
}

/// 物理片段
#[derive(Debug, Clone)]
struct PhysicalFragment {
    /// 内联尺寸（宽度）
    inline_size: LayoutUnit,

    /// 块尺寸（高度）
    block_size: LayoutUnit,

    /// 基线位置
    baseline: Option<LayoutUnit>,

    /// 外边距
    margins: BoxStrut,

    /// 边框
    borders: BoxStrut,

    /// 内边距
    padding: BoxStrut,
}

impl PhysicalFragment {
    fn inline_size(&self) -> LayoutUnit { self.inline_size }
    fn block_size(&self) -> LayoutUnit { self.block_size }
    fn baseline(&self) -> Option<LayoutUnit> { self.baseline }
    fn margins(&self) -> BoxStrut { self.margins.clone() }
}

/// FragmentBuilder 基类
/// 管理布局片段的构建过程
struct FragmentBuilder {
    /// 当前节点
    node: BlockNode,

    /// 计算样式
    style: ComputedStyle,

    /// 约束空间
    constraint_space: ConstraintSpace,

    /// 写入方向
    writing_direction: WritingDirectionMode,

    /// 内联尺寸
    inline_size: Option<LayoutUnit>,

    /// 块尺寸
    block_size: Option<LayoutUnit>,

    /// 基线映射表
    baselines: std::collections::HashMap<BaselineType, LayoutUnit>,

    /// Out-of-flow 定位元素列表
    oof_positioned_candidates: Vec<OutOfFlowPositionedCandidate>,

    /// 断点标记
    break_token: Option<BreakToken>,

    /// 是否在分片上下文中
    is_in_fragmentainer_context: bool,

    /// 是否有后代需要相对定位
    has_descendants_for_table_part: bool,
}

impl FragmentBuilder {
    /// 创建新的 FragmentBuilder
    fn new(
        node: BlockNode,
        style: ComputedStyle,
        constraint_space: ConstraintSpace,
    ) -> Self {
        let writing_direction = WritingDirectionMode {
            writing_mode: WritingMode::HorizontalTb,
            direction: Direction::Ltr,
        };

        Self {
            node,
            style,
            constraint_space,
            writing_direction,
            inline_size: None,
            block_size: None,
            baselines: std::collections::HashMap::new(),
            oof_positioned_candidates: Vec::new(),
            break_token: None,
            is_in_fragmentainer_context: false,
            has_descendants_for_table_part: false,
        }
    }

    /// 获取样式
    fn style(&self) -> &ComputedStyle {
        &self.style
    }

    /// 获取约束空间
    fn constraint_space(&self) -> &ConstraintSpace {
        &self.constraint_space
    }

    /// 获取写入方向
    fn writing_direction(&self) -> WritingDirectionMode {
        self.writing_direction
    }

    /// 设置内联尺寸
    fn set_inline_size(&mut self, size: LayoutUnit) {
        self.inline_size = Some(size);
    }

    /// 获取内联尺寸
    fn inline_size(&self) -> Option<LayoutUnit> {
        self.inline_size
    }

    /// 设置块尺寸
    fn set_block_size(&mut self, size: LayoutUnit) {
        self.block_size = Some(size);
    }

    /// 获取块尺寸
    fn block_size(&self) -> Option<LayoutUnit> {
        self.block_size
    }

    /// 检查是否已设置块尺寸
    fn has_block_size(&self) -> bool {
        self.block_size.is_some()
    }

    /// 添加 out-of-flow 定位元素候选
    fn add_out_of_flow_candidate(
        &mut self,
        node: BlockNode,
        static_position: LogicalOffset,
    ) {
        self.oof_positioned_candidates.push(OutOfFlowPositionedCandidate {
            node,
            static_position,
        });
    }

    /// 设置断点标记
    fn set_break_token(&mut self, token: BreakToken) {
        self.break_token = Some(token);
    }

    /// 设置基线
    fn set_baseline_internal(&mut self, baseline_type: BaselineType, offset: LayoutUnit) {
        self.baselines.insert(baseline_type, offset);
    }
}

/// BoxFragmentBuilder 扩展 FragmentBuilder
/// 专门用于构建盒子片段（Box Fragment）
struct BoxFragmentBuilder {
    /// 基类
    base: FragmentBuilder,

    /// 子片段列表（带位置）
    children: Vec<(Box<LayoutResult>, LogicalOffset)>,

    /// 边框 + 内边距
    border_padding: BoxStrut,

    /// 边框 + 滚动条 + 内边距
    border_scrollbar_padding: BoxStrut,

    /// 内边距
    padding: BoxStrut,

    /// 边框
    borders: BoxStrut,

    /// 滚动条尺寸
    scrollbar: BoxStrut,

    /// 是否需要已知的片段几何信息
    needs_known_fragment_geometry: bool,

    /// 是否发生了自身断裂
    did_break_self: bool,

    /// 已消耗的块尺寸（用于分片）
    consumed_block_size: LayoutUnit,

    /// 片段的总块尺寸
    fragments_total_block_size: Option<LayoutUnit>,

    /// 是否在数学公式上下文中
    is_math_ml: bool,

    /// MathML 绘制信息
    mathml_paint_info: Option<MathMLPaintInfo>,

    /// 表格折叠边框
    table_collapsed_borders: Option<TableCollapsedBorders>,

    /// 是否为表格部分
    is_table_part: bool,

    /// 是否为字段集容器
    is_fieldset_container: bool,

    /// 文本框修剪信息
    text_box_trim: Option<TextBoxTrim>,

    /// 是否应该在内部断裂
    should_break_inside: bool,
}

impl BoxFragmentBuilder {
    /// 创建新的 BoxFragmentBuilder
    fn new(params: LayoutAlgorithmParams) -> Self {
        let base = FragmentBuilder::new(
            params.node.clone(),
            params.node.style().clone(),
            params.constraint_space.clone(),
        );

        Self {
            base,
            children: Vec::new(),
            border_padding: BoxStrut::default(),
            border_scrollbar_padding: BoxStrut::default(),
            padding: BoxStrut::default(),
            borders: BoxStrut::default(),
            scrollbar: BoxStrut::default(),
            needs_known_fragment_geometry: false,
            did_break_self: false,
            consumed_block_size: LayoutUnit::zero(),
            fragments_total_block_size: None,
            is_math_ml: false,
            mathml_paint_info: None,
            table_collapsed_borders: None,
            is_table_part: false,
            is_fieldset_container: false,
            text_box_trim: None,
            should_break_inside: false,
        }
    }

    // ========================================================================
    // 尺寸设置方法
    // ========================================================================

    /// 设置内联尺寸
    fn set_inline_size(&mut self, size: LayoutUnit) {
        self.base.set_inline_size(size);
    }

    /// 设置块尺寸
    fn set_block_size(&mut self, size: LayoutUnit) {
        self.base.set_block_size(size);
    }

    /// 获取内联尺寸
    fn inline_size(&self) -> Option<LayoutUnit> {
        self.base.inline_size()
    }

    /// 获取块尺寸
    fn block_size(&self) -> Option<LayoutUnit> {
        self.base.block_size()
    }

    /// 设置片段的总块尺寸（用于分页）
    fn set_fragments_total_block_size(&mut self, size: LayoutUnit) {
        self.fragments_total_block_size = Some(size);
    }

    // ========================================================================
    // 边距、内边距、边框方法
    // ========================================================================

    /// 设置边框和内边距
    fn set_border_padding(&mut self, strut: BoxStrut) {
        self.border_padding = strut;
    }

    /// 获取边框和内边距
    fn border_padding(&self) -> &BoxStrut {
        &self.border_padding
    }

    /// 设置边框、滚动条和内边距
    fn set_border_scrollbar_padding(&mut self, strut: BoxStrut) {
        self.border_scrollbar_padding = strut;
    }

    /// 获取边框、滚动条和内边距
    fn border_scrollbar_padding(&self) -> &BoxStrut {
        &self.border_scrollbar_padding
    }

    /// 设置内边距
    fn set_padding(&mut self, strut: BoxStrut) {
        self.padding = strut;
    }

    /// 设置边框
    fn set_borders(&mut self, strut: BoxStrut) {
        self.borders = strut;
    }

    /// 设置滚动条
    fn set_scrollbar(&mut self, strut: BoxStrut) {
        self.scrollbar = strut;
    }

    // ========================================================================
    // 基线方法
    // ========================================================================

    /// 设置第一条基线
    fn set_first_baseline(&mut self, offset: LayoutUnit) {
        self.base.set_baseline_internal(BaselineType::First, offset);
    }

    /// 设置最后一条基线
    fn set_last_baseline(&mut self, offset: LayoutUnit) {
        self.base.set_baseline_internal(BaselineType::Last, offset);
    }

    /// 设置基线（快捷方法）
    fn set_baseline(&mut self, offset: LayoutUnit) {
        self.set_first_baseline(offset);
    }

    /// 同时设置两条基线
    fn set_baselines(&mut self, offset: LayoutUnit) {
        self.set_first_baseline(offset);
        self.set_last_baseline(offset);
    }

    /// 获取基线
    fn get_baseline(&self, baseline_type: BaselineType) -> Option<LayoutUnit> {
        self.base.baselines.get(&baseline_type).copied()
    }

    // ========================================================================
    // 子元素管理方法
    // ========================================================================

    /// 添加子片段
    ///
    /// # 参数
    /// - `child_result`: 子元素的布局结果
    /// - `offset`: 子元素相对于父容器的逻辑偏移
    fn add_child(
        &mut self,
        child_result: Box<LayoutResult>,
        offset: LogicalOffset,
    ) {
        self.children.push((child_result, offset));
    }

    /// 添加布局结果作为子元素（便捷方法）
    fn add_result(&mut self, result: Box<LayoutResult>, offset: LogicalOffset) {
        self.add_child(result, offset);
    }

    /// 移动所有子元素的位置
    ///
    /// # 参数
    /// - `inline_delta`: 内联方向的偏移量
    /// - `block_delta`: 块方向的偏移量
    fn move_children_in_block_direction(&mut self, delta: LayoutUnit) {
        for (_child, offset) in &mut self.children {
            offset.block_offset = offset.block_offset + delta;
        }
    }

    /// 移动所有子元素（内联和块方向）
    fn move_children(&mut self, inline_delta: LayoutUnit, block_delta: LayoutUnit) {
        for (_child, offset) in &mut self.children {
            offset.inline_offset = offset.inline_offset + inline_delta;
            offset.block_offset = offset.block_offset + block_delta;
        }
    }

    /// 获取子元素数量
    fn children_count(&self) -> usize {
        self.children.len()
    }

    // ========================================================================
    // 分片/分页方法
    // ========================================================================

    /// 设置已消耗的块尺寸
    fn set_consumed_block_size(&mut self, size: LayoutUnit) {
        self.consumed_block_size = size;
    }

    /// 获取已消耗的块尺寸
    fn consumed_block_size(&self) -> LayoutUnit {
        self.consumed_block_size
    }

    /// 设置是否发生了自身断裂
    fn set_did_break_self(&mut self, did_break: bool) {
        self.did_break_self = did_break;
    }

    /// 设置是否应该在内部断裂
    fn set_should_break_inside(&mut self, should_break: bool) {
        self.should_break_inside = should_break;
    }

    /// 检查是否应该在内部断裂
    fn should_break_inside(&self) -> bool {
        self.should_break_inside
    }

    /// 添加断点标记
    fn add_break_token(&mut self, token: BreakToken) {
        self.base.set_break_token(token);
    }

    /// 传播断点信息
    /// 将子元素的断点信息传播到父容器
    fn propagate_break_info(&mut self, child_result: &LayoutResult) {
        // 检查子元素是否有断点
        if let Some(child_break_token) = child_result.break_token() {
            // 更新父容器的分片状态
            self.should_break_inside = true;

            // 如果需要，创建父容器的断点标记
            // 这里简化处理，实际实现会更复杂
        }
    }

    // ========================================================================
    // 特殊内容类型方法
    // ========================================================================

    /// 设置 MathML 绘制信息
    fn set_mathml_paint_info(&mut self, info: MathMLPaintInfo) {
        self.is_math_ml = true;
        self.mathml_paint_info = Some(info);
    }

    /// 设置表格折叠边框
    fn set_table_collapsed_borders(&mut self, borders: TableCollapsedBorders) {
        self.table_collapsed_borders = Some(borders);
    }

    /// 标记为表格部分
    fn set_is_table_part(&mut self, is_table_part: bool) {
        self.is_table_part = is_table_part;
    }

    /// 设置文本框修剪信息
    fn set_text_box_trim(&mut self, trim: TextBoxTrim) {
        self.text_box_trim = Some(trim);
    }

    /// 设置初始文本框修剪
    /// 配置文本框是否应该在片段边界处修剪
    fn set_initial_text_box_trim(&mut self, trim_start: bool, trim_end: bool) {
        if trim_start || trim_end {
            self.text_box_trim = Some(TextBoxTrim {
                trim_start,
                trim_end,
            });
        }
    }

    // ========================================================================
    // Out-of-flow 定位
    // ========================================================================

    /// 添加 out-of-flow 定位的子元素候选
    fn add_out_of_flow_child_candidate(
        &mut self,
        child: BlockNode,
        static_position: LogicalOffset,
    ) {
        self.base.add_out_of_flow_candidate(child, static_position);
    }

    // ========================================================================
    // 片段生成方法
    // ========================================================================

    /// 将构建器转换为最终的盒子片段
    /// 这是主要的"完成"方法，生成物理片段
    fn to_box_fragment(&self) -> LayoutResult {
        // 确保尺寸已设置
        let inline_size = self.inline_size().unwrap_or(LayoutUnit::zero());
        let block_size = self.block_size().unwrap_or(LayoutUnit::zero());

        // 获取基线
        let baseline = self.get_baseline(BaselineType::First);

        // 创建物理片段
        let fragment = PhysicalFragment {
            inline_size,
            block_size,
            baseline,
            margins: BoxStrut::default(),
            borders: self.borders.clone(),
            padding: self.padding.clone(),
        };

        // 创建布局结果
        LayoutResult {
            fragment: Box::new(fragment),
            children: self.children.clone(),
            break_token: self.base.break_token.clone(),
            bfc_block_offset: None,
            bfc_line_offset: LayoutUnit::zero(),
        }
    }

    /// 获取约束空间（委托给基类）
    fn constraint_space(&self) -> &ConstraintSpace {
        self.base.constraint_space()
    }

    /// 获取样式（委托给基类）
    fn style(&self) -> &ComputedStyle {
        self.base.style()
    }

    /// 获取节点
    fn node(&self) -> &BlockNode {
        &self.base.node
    }
}

// 辅助结构

/// MathML 绘制信息
#[derive(Debug, Clone)]
struct MathMLPaintInfo {
    /// 上标的缩放比例
    superscript_scale: f32,

    /// 下标的缩放比例
    subscript_scale: f32,

    /// 额外的绘制属性
    properties: Vec<(String, String)>,
}

/// 表格折叠边框
#[derive(Debug, Clone)]
struct TableCollapsedBorders {
    /// 边框数据
    borders: Vec<CollapsedBorder>,
}

#[derive(Debug, Clone)]
struct CollapsedBorder {
    width: LayoutUnit,
    style: BorderStyle,
}

#[derive(Debug, Clone, Copy)]
enum BorderStyle {
    None,
    Solid,
    Dotted,
    Dashed,
    Double,
}

/// 文本框修剪
#[derive(Debug, Clone, Copy)]
struct TextBoxTrim {
    /// 是否修剪开始处
    trim_start: bool,

    /// 是否修剪结束处
    trim_end: bool,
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

/// 布局结果
/// 包含布局完成后的所有信息
#[derive(Clone)]
struct LayoutResult {
    /// 物理片段
    fragment: Box<PhysicalFragment>,

    /// 子元素列表（带位置）
    children: Vec<(Box<LayoutResult>, LogicalOffset)>,

    /// 断点标记（用于分页）
    break_token: Option<BreakToken>,

    /// BFC (Block Formatting Context) 块偏移
    bfc_block_offset: Option<LayoutUnit>,

    /// BFC 行偏移
    bfc_line_offset: LayoutUnit,
}

impl LayoutResult {
    /// 获取物理片段
    fn physical_fragment(&self) -> &PhysicalFragment {
        &self.fragment
    }

    /// 获取断点标记
    fn break_token(&self) -> Option<&BreakToken> {
        self.break_token.as_ref()
    }

    /// 获取内联尺寸
    fn inline_size(&self) -> LayoutUnit {
        self.fragment.inline_size
    }

    /// 获取块尺寸
    fn block_size(&self) -> LayoutUnit {
        self.fragment.block_size
    }
}

/// 块节点
/// 代表布局树中的一个块级节点
#[derive(Clone)]
struct BlockNode;

impl BlockNode {
    /// 获取 DOM 节点
    fn get_dom_node(&self) -> Option<DOMNode> {
        None
    }

    /// 获取样式
    fn style(&self) -> &ComputedStyle {
        unimplemented!()
    }

    /// 检查是否是 mmultiscripts 元素
    fn is_mmultiscripts(&self) -> bool {
        false
    }

    /// 获取子节点迭代器
    fn children(&self) -> impl Iterator<Item = BlockNode> {
        std::iter::empty()
    }

    /// 执行布局
    fn layout(&self, _constraint_space: &ConstraintSpace) -> LayoutResult {
        unimplemented!()
    }

    /// 计算最小/最大尺寸
    fn compute_min_max_sizes(&self, _input: &MinMaxSizesFloatInput) -> MinMaxSizesResult {
        MinMaxSizesResult::default()
    }

    /// 获取 MATH 斜体修正值
    fn get_math_italic_correction(&self) -> Option<f32> {
        None
    }
}

/// DOM 节点
struct DOMNode;

impl DOMNode {
    /// 转换为 MathML 元素
    fn as_mathml_element(&self) -> Option<MathMLElement> {
        None
    }
}

/// MathML 元素
struct MathMLElement;

impl MathMLElement {
    /// 检查标签名
    fn has_tag_name(&self, _tag: &str) -> bool {
        false
    }
}

/// 约束空间
/// 包含布局约束信息
#[derive(Clone)]
struct ConstraintSpace;

impl ConstraintSpace {
    /// 设置是否在数学脚本上下文中
    fn set_is_in_math_script_context(&mut self, _is_in: bool) {
        // 实现略
    }
}

/// 布局算法参数
struct LayoutAlgorithmParams {
    /// 当前节点
    node: BlockNode,

    /// 约束空间
    constraint_space: ConstraintSpace,
}

impl LayoutAlgorithmParams {
    /// 创建新的参数
    fn new(node: BlockNode, constraint_space: ConstraintSpace) -> Self {
        Self {
            node,
            constraint_space,
        }
    }
}

/// 计算样式
/// 包含元素的所有计算后的 CSS 属性
#[derive(Clone)]
struct ComputedStyle;

impl ComputedStyle {
    /// 获取字体大小
    fn font_size(&self) -> f32 {
        16.0 // 默认字体大小
    }

    /// 获取 x-height（小写字母 x 的高度）
    fn x_height(&self) -> f32 {
        self.font_size() * 0.5 // 通常约为字体大小的一半
    }
}

/// 逻辑偏移
/// 在逻辑坐标系中表示位置（考虑写入方向）
#[derive(Debug, Clone, Copy)]
struct LogicalOffset {
    /// 内联方向偏移（通常是水平方向）
    inline_offset: LayoutUnit,

    /// 块方向偏移（通常是垂直方向）
    block_offset: LayoutUnit,
}

impl LogicalOffset {
    /// 创建新的逻辑偏移
    fn new(inline_offset: LayoutUnit, block_offset: LayoutUnit) -> Self {
        Self {
            inline_offset,
            block_offset,
        }
    }

    /// 创建零偏移
    fn zero() -> Self {
        Self {
            inline_offset: LayoutUnit::zero(),
            block_offset: LayoutUnit::zero(),
        }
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

#[allow(dead_code)]
fn example_usage() {
    // 示例 1: 使用 MathScriptsLayoutAlgorithm
    let params = LayoutAlgorithmParams {
        node: BlockNode,
        constraint_space: ConstraintSpace,
    };

    let mut algorithm = MathScriptsLayoutAlgorithm::new(params.clone());

    // 执行布局
    let result = algorithm.layout();

    // 或计算内在尺寸
    let input = MinMaxSizesFloatInput;
    let sizes = algorithm.compute_min_max_sizes(&input);

    println!("布局完成，尺寸: {}x{}", result.inline_size().0, result.block_size().0);
}

#[allow(dead_code)]
fn example_box_fragment_builder_usage() {
    // 示例 2: 直接使用 BoxFragmentBuilder
    let params = LayoutAlgorithmParams {
        node: BlockNode,
        constraint_space: ConstraintSpace,
    };

    let mut builder = BoxFragmentBuilder::new(params);

    // 设置容器尺寸
    builder.set_inline_size(LayoutUnit::from(200.0));
    builder.set_block_size(LayoutUnit::from(100.0));

    // 设置边框和内边距
    builder.set_padding(BoxStrut {
        top: LayoutUnit::from(10.0),
        right: LayoutUnit::from(10.0),
        bottom: LayoutUnit::from(10.0),
        left: LayoutUnit::from(10.0),
    });

    // 设置基线
    builder.set_baseline(LayoutUnit::from(50.0));

    // 添加子元素（假设已有布局结果）
    // let child_result = child_node.layout(&constraint_space);
    // builder.add_child(
    //     Box::new(child_result),
    //     LogicalOffset::new(LayoutUnit::from(10.0), LayoutUnit::from(20.0))
    // );

    // 完成布局，生成片段
    let result = builder.to_box_fragment();

    println!("片段生成完成，子元素数量: {}", result.children.len());
}

#[allow(dead_code)]
fn example_fragmentation_usage() {
    // 示例 3: 分页/分栏场景
    let params = LayoutAlgorithmParams {
        node: BlockNode,
        constraint_space: ConstraintSpace,
    };

    let mut builder = BoxFragmentBuilder::new(params);

    // 设置已消耗的块尺寸（用于分页）
    builder.set_consumed_block_size(LayoutUnit::from(500.0));

    // 设置总块尺寸
    builder.set_fragments_total_block_size(LayoutUnit::from(1000.0));

    // 标记发生了断裂
    builder.set_did_break_self(true);

    // 添加断点标记
    let break_token = BreakToken {
        is_forced_break: false,
        consumed_block_size: LayoutUnit::from(500.0),
        child_break_tokens: Vec::new(),
    };
    builder.add_break_token(break_token);

    let result = builder.to_box_fragment();

    if let Some(token) = result.break_token() {
        println!("发生分页，已消耗: {}", token.consumed_block_size.0);
    }
}

#[allow(dead_code)]
fn example_mathml_specific_usage() {
    // 示例 4: MathML 特定功能
    let params = LayoutAlgorithmParams {
        node: BlockNode,
        constraint_space: ConstraintSpace,
    };

    let mut builder = BoxFragmentBuilder::new(params);

    // 设置 MathML 绘制信息
    let mathml_info = MathMLPaintInfo {
        superscript_scale: 0.7,
        subscript_scale: 0.7,
        properties: vec![
            ("display".to_string(), "block".to_string()),
        ],
    };
    builder.set_mathml_paint_info(mathml_info);

    // 设置尺寸
    builder.set_inline_size(LayoutUnit::from(150.0));
    builder.set_block_size(LayoutUnit::from(80.0));
    builder.set_baseline(LayoutUnit::from(40.0));

    let result = builder.to_box_fragment();

    println!("MathML 布局完成");
}
