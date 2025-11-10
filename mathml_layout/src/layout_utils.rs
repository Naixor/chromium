//! 布局工具函数
//!
//! 此模块包含 MathML 布局算法使用的各种工具函数

use crate::types::*;

// ============================================================================
// OpenType MATH 表常量查询
// ============================================================================

/// 从 OpenType MATH 表获取常量值
///
/// 这是一个模拟函数，实际实现需要解析字体文件
pub fn get_math_constant(font_size: f32, constant: MathConstants) -> Option<LayoutUnit> {
    let x_height = font_size * 0.5; // 近似值

    // 基于 W3C MathML Core 规范的回退值
    let value = match constant {
        MathConstants::SpaceAfterScript => font_size * 0.05,
        MathConstants::SubscriptShiftDown => x_height * 0.3,
        MathConstants::SuperscriptShiftUp => x_height * 0.6,
        MathConstants::SubscriptBaselineDropMin => x_height * 0.2,
        MathConstants::SuperscriptBaselineDropMax => x_height * 0.4,
        MathConstants::SubSuperscriptGapMin => x_height * 0.15,
        MathConstants::SuperscriptBottomMin => x_height * 0.25,
        MathConstants::SubscriptTopMax => -x_height * 0.25,

        // 分数相关
        MathConstants::FractionNumeratorShiftUp => x_height * 0.7,
        MathConstants::FractionNumeratorDisplayStyleShiftUp => x_height * 0.9,
        MathConstants::FractionDenominatorShiftDown => x_height * 0.7,
        MathConstants::FractionDenominatorDisplayStyleShiftDown => x_height * 0.9,
        MathConstants::FractionNumeratorGapMin => font_size * 0.05,
        MathConstants::FractionNumDisplayStyleGapMin => font_size * 0.1,
        MathConstants::FractionDenominatorGapMin => font_size * 0.05,
        MathConstants::FractionDenomDisplayStyleGapMin => font_size * 0.1,
        MathConstants::FractionRuleThickness => font_size * 0.04,

        // 根号相关
        MathConstants::RadicalVerticalGap => font_size * 0.05,
        MathConstants::RadicalDisplayStyleVerticalGap => font_size * 0.1,
        MathConstants::RadicalRuleThickness => font_size * 0.04,
        MathConstants::RadicalExtraAscender => font_size * 0.05,
        MathConstants::RadicalKernBeforeDegree => font_size * 0.2,
        MathConstants::RadicalKernAfterDegree => -font_size * 0.1,

        // 上划线/下划线相关
        MathConstants::UnderbarVerticalGap => font_size * 0.05,
        MathConstants::UnderbarRuleThickness => font_size * 0.04,
        MathConstants::UnderbarExtraDescender => font_size * 0.05,
        MathConstants::OverbarVerticalGap => font_size * 0.05,
        MathConstants::OverbarRuleThickness => font_size * 0.04,
        MathConstants::OverbarExtraAscender => font_size * 0.05,

        // 其他
        MathConstants::AxisHeight => x_height * 0.5,
    };

    Some(LayoutUnit::from_f32(value))
}

// ============================================================================
// 脚本垂直参数
// ============================================================================

/// 脚本元素的垂直布局参数
#[derive(Debug, Clone)]
pub struct ScriptsVerticalParameters {
    pub subscript_shift_down: LayoutUnit,
    pub superscript_shift_up: LayoutUnit,
    pub subscript_baseline_drop_min: LayoutUnit,
    pub superscript_baseline_drop_max: LayoutUnit,
    pub sub_superscript_gap_min: LayoutUnit,
    pub superscript_bottom_min: LayoutUnit,
    pub subscript_top_max: LayoutUnit,
}

impl ScriptsVerticalParameters {
    /// 获取脚本的垂直参数
    pub fn from_font(font_size: f32) -> Self {
        Self {
            subscript_shift_down: get_math_constant(font_size, MathConstants::SubscriptShiftDown)
                .unwrap_or(LayoutUnit::zero()),
            superscript_shift_up: get_math_constant(font_size, MathConstants::SuperscriptShiftUp)
                .unwrap_or(LayoutUnit::zero()),
            subscript_baseline_drop_min: get_math_constant(
                font_size,
                MathConstants::SubscriptBaselineDropMin,
            )
            .unwrap_or(LayoutUnit::zero()),
            superscript_baseline_drop_max: get_math_constant(
                font_size,
                MathConstants::SuperscriptBaselineDropMax,
            )
            .unwrap_or(LayoutUnit::zero()),
            sub_superscript_gap_min: get_math_constant(
                font_size,
                MathConstants::SubSuperscriptGapMin,
            )
            .unwrap_or(LayoutUnit::zero()),
            superscript_bottom_min: get_math_constant(font_size, MathConstants::SuperscriptBottomMin)
                .unwrap_or(LayoutUnit::zero()),
            subscript_top_max: get_math_constant(font_size, MathConstants::SubscriptTopMax)
                .unwrap_or(LayoutUnit::zero()),
        }
    }
}

// ============================================================================
// 分数参数
// ============================================================================

/// 分数元素的垂直布局参数
#[derive(Debug, Clone)]
pub struct FractionParameters {
    pub numerator_shift_up: LayoutUnit,
    pub denominator_shift_down: LayoutUnit,
    pub numerator_gap_min: LayoutUnit,
    pub denominator_gap_min: LayoutUnit,
    pub rule_thickness: LayoutUnit,
}

impl FractionParameters {
    /// 获取分数的垂直参数
    pub fn from_font(font_size: f32, is_display_style: bool) -> Self {
        let numerator_shift = if is_display_style {
            MathConstants::FractionNumeratorDisplayStyleShiftUp
        } else {
            MathConstants::FractionNumeratorShiftUp
        };

        let denominator_shift = if is_display_style {
            MathConstants::FractionDenominatorDisplayStyleShiftDown
        } else {
            MathConstants::FractionDenominatorShiftDown
        };

        let numerator_gap = if is_display_style {
            MathConstants::FractionNumDisplayStyleGapMin
        } else {
            MathConstants::FractionNumeratorGapMin
        };

        let denominator_gap = if is_display_style {
            MathConstants::FractionDenomDisplayStyleGapMin
        } else {
            MathConstants::FractionDenominatorGapMin
        };

        Self {
            numerator_shift_up: get_math_constant(font_size, numerator_shift)
                .unwrap_or(LayoutUnit::zero()),
            denominator_shift_down: get_math_constant(font_size, denominator_shift)
                .unwrap_or(LayoutUnit::zero()),
            numerator_gap_min: get_math_constant(font_size, numerator_gap)
                .unwrap_or(LayoutUnit::zero()),
            denominator_gap_min: get_math_constant(font_size, denominator_gap)
                .unwrap_or(LayoutUnit::zero()),
            rule_thickness: get_math_constant(font_size, MathConstants::FractionRuleThickness)
                .unwrap_or(LayoutUnit::from_f32(1.0)),
        }
    }
}

// ============================================================================
// 根号参数
// ============================================================================

/// 根号元素的垂直布局参数
#[derive(Debug, Clone)]
pub struct RadicalParameters {
    pub vertical_gap: LayoutUnit,
    pub rule_thickness: LayoutUnit,
    pub extra_ascender: LayoutUnit,
    pub kern_before_degree: LayoutUnit,
    pub kern_after_degree: LayoutUnit,
}

impl RadicalParameters {
    /// 获取根号的参数
    pub fn from_font(font_size: f32, is_display_style: bool) -> Self {
        let vertical_gap = if is_display_style {
            MathConstants::RadicalDisplayStyleVerticalGap
        } else {
            MathConstants::RadicalVerticalGap
        };

        Self {
            vertical_gap: get_math_constant(font_size, vertical_gap)
                .unwrap_or(LayoutUnit::zero()),
            rule_thickness: get_math_constant(font_size, MathConstants::RadicalRuleThickness)
                .unwrap_or(LayoutUnit::from_f32(1.0)),
            extra_ascender: get_math_constant(font_size, MathConstants::RadicalExtraAscender)
                .unwrap_or(LayoutUnit::zero()),
            kern_before_degree: get_math_constant(font_size, MathConstants::RadicalKernBeforeDegree)
                .unwrap_or(LayoutUnit::zero()),
            kern_after_degree: get_math_constant(font_size, MathConstants::RadicalKernAfterDegree)
                .unwrap_or(LayoutUnit::zero()),
        }
    }
}

// ============================================================================
// 验证函数
// ============================================================================

/// 检查分数元素是否有效（需要恰好 2 个子元素）
pub fn is_valid_fraction(children_count: usize) -> bool {
    children_count == 2
}

/// 检查根号元素是否有效（需要 1 或 2 个子元素）
pub fn is_valid_radical(children_count: usize) -> bool {
    children_count == 1 || children_count == 2
}

/// 检查脚本元素是否有效
pub fn is_valid_script(element_type: MathMLElementType, children_count: usize) -> bool {
    match element_type {
        MathMLElementType::MSub | MathMLElementType::MSup => children_count == 2,
        MathMLElementType::MSubSup => children_count == 3,
        MathMLElementType::MMultiscripts => children_count >= 1,
        _ => false,
    }
}

// ============================================================================
// 度量计算
// ============================================================================

/// ChildMetrics 存储子元素的度量信息
#[derive(Debug, Clone)]
pub struct ChildMetrics {
    pub inline_size: LayoutUnit,
    pub ascent: LayoutUnit,
    pub descent: LayoutUnit,
    pub italic_correction: LayoutUnit,
}

impl ChildMetrics {
    pub fn new(
        inline_size: LayoutUnit,
        ascent: LayoutUnit,
        descent: LayoutUnit,
        italic_correction: LayoutUnit,
    ) -> Self {
        Self {
            inline_size,
            ascent,
            descent,
            italic_correction,
        }
    }

    pub fn block_size(&self) -> LayoutUnit {
        self.ascent + self.descent
    }
}

/// 从布局结果中提取度量信息
pub fn extract_child_metrics(result: &crate::fragment::LayoutResult) -> ChildMetrics {
    let fragment = result.physical_fragment();
    let block_size = fragment.block_size();
    let ascent = fragment.baseline().unwrap_or(block_size);
    let descent = block_size - ascent;

    ChildMetrics {
        inline_size: fragment.inline_size(),
        ascent,
        descent,
        italic_correction: LayoutUnit::zero(), // 简化实现
    }
}
