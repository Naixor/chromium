//! 片段构建和布局结果
//!
//! 此模块包含片段构建器和布局结果相关的类型

use crate::types::*;
use std::collections::HashMap;

// ============================================================================
// PhysicalFragment - 物理片段
// ============================================================================

/// PhysicalFragment 表示物理坐标系中的布局片段
#[derive(Debug, Clone)]
pub struct PhysicalFragment {
    pub inline_size: LayoutUnit,
    pub block_size: LayoutUnit,
    pub baseline: Option<LayoutUnit>,
    pub margins: BoxStrut,
    pub borders: BoxStrut,
    pub padding: BoxStrut,
}

impl PhysicalFragment {
    pub fn new(inline_size: LayoutUnit, block_size: LayoutUnit) -> Self {
        Self {
            inline_size,
            block_size,
            baseline: None,
            margins: BoxStrut::default(),
            borders: BoxStrut::default(),
            padding: BoxStrut::default(),
        }
    }

    pub fn inline_size(&self) -> LayoutUnit {
        self.inline_size
    }

    pub fn block_size(&self) -> LayoutUnit {
        self.block_size
    }

    pub fn baseline(&self) -> Option<LayoutUnit> {
        self.baseline
    }
}

// ============================================================================
// BreakToken - 断点标记
// ============================================================================

/// BreakToken 用于分页/分栏场景
#[derive(Debug, Clone)]
pub struct BreakToken {
    pub is_forced_break: bool,
    pub consumed_block_size: LayoutUnit,
    pub child_break_tokens: Vec<Box<BreakToken>>,
}

// ============================================================================
// LayoutResult - 布局结果
// ============================================================================

/// LayoutResult 包含完整的布局结果
#[derive(Clone)]
pub struct LayoutResult {
    pub fragment: Box<PhysicalFragment>,
    pub children: Vec<(Box<LayoutResult>, LogicalOffset)>,
    pub break_token: Option<BreakToken>,
    pub bfc_block_offset: Option<LayoutUnit>,
    pub bfc_line_offset: LayoutUnit,
}

impl LayoutResult {
    pub fn new(fragment: PhysicalFragment) -> Self {
        Self {
            fragment: Box::new(fragment),
            children: Vec::new(),
            break_token: None,
            bfc_block_offset: None,
            bfc_line_offset: LayoutUnit::zero(),
        }
    }

    pub fn physical_fragment(&self) -> &PhysicalFragment {
        &self.fragment
    }

    pub fn break_token(&self) -> Option<&BreakToken> {
        self.break_token.as_ref()
    }

    pub fn inline_size(&self) -> LayoutUnit {
        self.fragment.inline_size
    }

    pub fn block_size(&self) -> LayoutUnit {
        self.fragment.block_size
    }
}

// ============================================================================
// OutOfFlowPositionedCandidate - Out-of-flow 定位候选
// ============================================================================

pub struct OutOfFlowPositionedCandidate {
    pub node_id: usize,
    pub static_position: LogicalOffset,
}

// ============================================================================
// FragmentBuilder - 片段构建器基类
// ============================================================================

/// FragmentBuilder 管理布局片段的构建过程
pub struct FragmentBuilder {
    pub inline_size: Option<LayoutUnit>,
    pub block_size: Option<LayoutUnit>,
    pub baselines: HashMap<BaselineType, LayoutUnit>,
    pub oof_positioned_candidates: Vec<OutOfFlowPositionedCandidate>,
    pub break_token: Option<BreakToken>,
    pub writing_direction: WritingDirectionMode,
}

impl FragmentBuilder {
    pub fn new() -> Self {
        Self {
            inline_size: None,
            block_size: None,
            baselines: HashMap::new(),
            oof_positioned_candidates: Vec::new(),
            break_token: None,
            writing_direction: WritingDirectionMode::default(),
        }
    }

    pub fn set_inline_size(&mut self, size: LayoutUnit) {
        self.inline_size = Some(size);
    }

    pub fn set_block_size(&mut self, size: LayoutUnit) {
        self.block_size = Some(size);
    }

    pub fn inline_size(&self) -> Option<LayoutUnit> {
        self.inline_size
    }

    pub fn block_size(&self) -> Option<LayoutUnit> {
        self.block_size
    }

    pub fn set_baseline(&mut self, baseline_type: BaselineType, offset: LayoutUnit) {
        self.baselines.insert(baseline_type, offset);
    }

    pub fn get_baseline(&self, baseline_type: BaselineType) -> Option<LayoutUnit> {
        self.baselines.get(&baseline_type).copied()
    }
}

impl Default for FragmentBuilder {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// BoxFragmentBuilder - 盒子片段构建器
// ============================================================================

/// BoxFragmentBuilder 专门用于构建盒子片段
pub struct BoxFragmentBuilder {
    pub base: FragmentBuilder,
    pub children: Vec<(Box<LayoutResult>, LogicalOffset)>,
    pub border_padding: BoxStrut,
    pub padding: BoxStrut,
    pub borders: BoxStrut,
}

impl BoxFragmentBuilder {
    pub fn new() -> Self {
        Self {
            base: FragmentBuilder::new(),
            children: Vec::new(),
            border_padding: BoxStrut::default(),
            padding: BoxStrut::default(),
            borders: BoxStrut::default(),
        }
    }

    pub fn set_inline_size(&mut self, size: LayoutUnit) {
        self.base.set_inline_size(size);
    }

    pub fn set_block_size(&mut self, size: LayoutUnit) {
        self.base.set_block_size(size);
    }

    pub fn inline_size(&self) -> Option<LayoutUnit> {
        self.base.inline_size()
    }

    pub fn block_size(&self) -> Option<LayoutUnit> {
        self.base.block_size()
    }

    pub fn set_baseline(&mut self, offset: LayoutUnit) {
        self.base.set_baseline(BaselineType::First, offset);
    }

    pub fn set_baselines(&mut self, offset: LayoutUnit) {
        self.base.set_baseline(BaselineType::First, offset);
        self.base.set_baseline(BaselineType::Last, offset);
    }

    pub fn get_baseline(&self, baseline_type: BaselineType) -> Option<LayoutUnit> {
        self.base.get_baseline(baseline_type)
    }

    pub fn add_child(&mut self, child_result: LayoutResult, offset: LogicalOffset) {
        self.children.push((Box::new(child_result), offset));
    }

    pub fn move_children_in_block_direction(&mut self, delta: LayoutUnit) {
        for (_child, offset) in &mut self.children {
            offset.block_offset = offset.block_offset + delta;
        }
    }

    pub fn to_box_fragment(self) -> LayoutResult {
        let inline_size = self.inline_size().unwrap_or(LayoutUnit::zero());
        let block_size = self.block_size().unwrap_or(LayoutUnit::zero());

        let baseline = self.get_baseline(BaselineType::First);

        let mut fragment = PhysicalFragment::new(inline_size, block_size);
        fragment.baseline = baseline;
        fragment.borders = self.borders;
        fragment.padding = self.padding;

        LayoutResult {
            fragment: Box::new(fragment),
            children: self.children,
            break_token: self.base.break_token,
            bfc_block_offset: None,
            bfc_line_offset: LayoutUnit::zero(),
        }
    }
}

impl Default for BoxFragmentBuilder {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// MathMLPaintInfo - MathML 绘制信息
// ============================================================================

/// MathMLPaintInfo 包含 MathML 元素的绘制信息
#[derive(Debug, Clone)]
pub struct MathMLPaintInfo {
    pub radical_base_inline_size: LayoutUnit,
    pub radical_operator_inline_offset: LayoutUnit,
}

impl MathMLPaintInfo {
    pub fn new() -> Self {
        Self {
            radical_base_inline_size: LayoutUnit::zero(),
            radical_operator_inline_offset: LayoutUnit::zero(),
        }
    }
}

impl Default for MathMLPaintInfo {
    fn default() -> Self {
        Self::new()
    }
}
