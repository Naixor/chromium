//! 基础类型定义
//!
//! 此模块包含布局算法使用的所有基础类型和数据结构

use std::ops::{Add, Sub, AddAssign, SubAssign, Mul, Div};
use std::cmp::Ordering;

// ============================================================================
// LayoutUnit - 布局单位
// ============================================================================

/// LayoutUnit 表示固定精度的布局单位
///
/// 使用定点数表示，内部存储为 i32，精度为 1/64 像素
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LayoutUnit(i32);

impl LayoutUnit {
    /// 定点数的分数位数
    pub const FIXED_POINT_DENOMINATOR: i32 = 64;

    /// 零值
    pub const fn zero() -> Self {
        Self(0)
    }

    /// 从浮点数创建
    pub fn from_f32(value: f32) -> Self {
        Self((value * Self::FIXED_POINT_DENOMINATOR as f32) as i32)
    }

    /// 从整数创建
    pub fn from_i32(value: i32) -> Self {
        Self(value * Self::FIXED_POINT_DENOMINATOR)
    }

    /// 转换为浮点数
    pub fn to_f32(self) -> f32 {
        self.0 as f32 / Self::FIXED_POINT_DENOMINATOR as f32
    }

    /// 取最大值
    pub fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }

    /// 取最小值
    pub fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }

    /// 取绝对值
    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// 限制在范围内
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self(self.0.clamp(min.0, max.0))
    }
}

impl Add for LayoutUnit {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub for LayoutUnit {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl Mul<f32> for LayoutUnit {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self((self.0 as f32 * rhs) as i32)
    }
}

impl Div<f32> for LayoutUnit {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Self((self.0 as f32 / rhs) as i32)
    }
}

impl AddAssign for LayoutUnit {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl SubAssign for LayoutUnit {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl PartialOrd for LayoutUnit {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LayoutUnit {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl Default for LayoutUnit {
    fn default() -> Self {
        Self::zero()
    }
}

// ============================================================================
// BoxStrut - 盒子边距
// ============================================================================

/// BoxStrut 表示盒子的四边边距（边框、内边距、外边距等）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoxStrut {
    pub top: LayoutUnit,
    pub right: LayoutUnit,
    pub bottom: LayoutUnit,
    pub left: LayoutUnit,
}

impl BoxStrut {
    /// 创建新的 BoxStrut
    pub fn new(top: LayoutUnit, right: LayoutUnit, bottom: LayoutUnit, left: LayoutUnit) -> Self {
        Self { top, right, bottom, left }
    }

    /// 创建所有边相同的 BoxStrut
    pub fn uniform(value: LayoutUnit) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// 内联方向（左+右）的和
    pub fn inline_sum(self) -> LayoutUnit {
        self.left + self.right
    }

    /// 块方向（上+下）的和
    pub fn block_sum(self) -> LayoutUnit {
        self.top + self.bottom
    }

    /// 是否为零
    pub fn is_zero(self) -> bool {
        self.top == LayoutUnit::zero()
            && self.right == LayoutUnit::zero()
            && self.bottom == LayoutUnit::zero()
            && self.left == LayoutUnit::zero()
    }
}

// ============================================================================
// LogicalOffset - 逻辑偏移
// ============================================================================

/// LogicalOffset 表示逻辑坐标系中的偏移
///
/// 逻辑坐标系考虑了写入方向（writing-mode）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LogicalOffset {
    pub inline_offset: LayoutUnit,
    pub block_offset: LayoutUnit,
}

impl LogicalOffset {
    /// 创建新的逻辑偏移
    pub fn new(inline_offset: LayoutUnit, block_offset: LayoutUnit) -> Self {
        Self { inline_offset, block_offset }
    }

    /// 零偏移
    pub fn zero() -> Self {
        Self::default()
    }
}

// ============================================================================
// LogicalSize - 逻辑尺寸
// ============================================================================

/// LogicalSize 表示逻辑坐标系中的尺寸
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LogicalSize {
    pub inline_size: LayoutUnit,
    pub block_size: LayoutUnit,
}

impl LogicalSize {
    /// 创建新的逻辑尺寸
    pub fn new(inline_size: LayoutUnit, block_size: LayoutUnit) -> Self {
        Self { inline_size, block_size }
    }

    /// 零尺寸
    pub fn zero() -> Self {
        Self::default()
    }
}

// ============================================================================
// WritingMode - 写入模式
// ============================================================================

/// WritingMode 表示文本的书写方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritingMode {
    /// 水平从上到下（默认）
    HorizontalTb,
    /// 垂直从右到左
    VerticalRl,
    /// 垂直从左到右
    VerticalLr,
}

impl Default for WritingMode {
    fn default() -> Self {
        WritingMode::HorizontalTb
    }
}

/// Direction 表示文本方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// 从左到右
    Ltr,
    /// 从右到左
    Rtl,
}

impl Default for Direction {
    fn default() -> Self {
        Direction::Ltr
    }
}

/// WritingDirectionMode 组合了写入模式和文本方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WritingDirectionMode {
    pub writing_mode: WritingMode,
    pub direction: Direction,
}

// ============================================================================
// BaselineType - 基线类型
// ============================================================================

/// BaselineType 表示不同的基线类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BaselineType {
    /// 第一条基线（用于对齐容器的顶部）
    First,
    /// 最后一条基线（用于对齐容器的底部）
    Last,
}

// ============================================================================
// MathConstants - OpenType MATH 表常量
// ============================================================================

/// MathConstants 枚举所有 OpenType MATH 表中的常量
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathConstants {
    // 脚本相关
    SpaceAfterScript,
    SubscriptShiftDown,
    SuperscriptShiftUp,
    SubscriptBaselineDropMin,
    SuperscriptBaselineDropMax,
    SubSuperscriptGapMin,
    SuperscriptBottomMin,
    SubscriptTopMax,

    // 分数相关
    FractionNumeratorShiftUp,
    FractionNumeratorDisplayStyleShiftUp,
    FractionDenominatorShiftDown,
    FractionDenominatorDisplayStyleShiftDown,
    FractionNumeratorGapMin,
    FractionNumDisplayStyleGapMin,
    FractionDenominatorGapMin,
    FractionDenomDisplayStyleGapMin,
    FractionRuleThickness,

    // 根号相关
    RadicalVerticalGap,
    RadicalDisplayStyleVerticalGap,
    RadicalRuleThickness,
    RadicalExtraAscender,
    RadicalKernBeforeDegree,
    RadicalKernAfterDegree,

    // 上划线/下划线相关
    UnderbarVerticalGap,
    UnderbarRuleThickness,
    UnderbarExtraDescender,
    OverbarVerticalGap,
    OverbarRuleThickness,
    OverbarExtraAscender,

    // 其他
    AxisHeight,
}

// ============================================================================
// MathMLElementType - MathML 元素类型
// ============================================================================

/// MathMLElementType 表示不同的 MathML 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathMLElementType {
    /// 未知元素
    Unknown,
    /// 数学公式根元素 <math>
    Math,
    /// 行内元素容器 <mrow>
    MRow,
    /// 分数 <mfrac>
    MFrac,
    /// 下标 <msub>
    MSub,
    /// 上标 <msup>
    MSup,
    /// 上下标 <msubsup>
    MSubSup,
    /// 多重脚本 <mmultiscripts>
    MMultiscripts,
    /// 根号 <msqrt>, <mroot>
    MRadical,
    /// 上划线 <mover>
    MOver,
    /// 下划线 <munder>
    MUnder,
    /// 上下划线 <munderover>
    MUnderOver,
    /// 运算符 <mo>
    MOperator,
    /// 标识符 <mi>
    MIdentifier,
    /// 数字 <mn>
    MNumber,
    /// 文本 <mtext>
    MText,
    /// 空格 <mspace>
    MSpace,
    /// 填充 <mpadded>
    MPadded,
}

// ============================================================================
// MinMaxSizesResult - 最小最大尺寸结果
// ============================================================================

/// MinMaxSizesResult 包含计算得到的最小和最大内容尺寸
#[derive(Debug, Clone, Copy, Default)]
pub struct MinMaxSizesResult {
    pub min_size: LayoutUnit,
    pub max_size: LayoutUnit,
}

impl MinMaxSizesResult {
    pub fn new(min_size: LayoutUnit, max_size: LayoutUnit) -> Self {
        Self { min_size, max_size }
    }

    pub fn encompass(&mut self, other: Self) {
        self.min_size = self.min_size.max(other.min_size);
        self.max_size = self.max_size.max(other.max_size);
    }
}

/// MinMaxSizesFloatInput 用于计算最小最大尺寸的输入参数
#[derive(Debug, Clone, Copy, Default)]
pub struct MinMaxSizesFloatInput {
    pub float_left_inline_size: LayoutUnit,
    pub float_right_inline_size: LayoutUnit,
}
