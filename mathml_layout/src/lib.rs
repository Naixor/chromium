//! MathML Layout Engine
//!
//! 基于 Chromium Blink 引擎的 MathML 布局算法 Rust 实现
//!
//! 此库实现了完整的 MathML (Mathematical Markup Language) 布局算法，
//! 符合 W3C MathML Core 规范。

pub mod types;
pub mod fragment;
pub mod layout_utils;
pub mod algorithms;

// 重新导出常用类型
pub use types::*;
pub use fragment::*;
pub use layout_utils::*;
pub use algorithms::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layout_unit_operations() {
        let a = LayoutUnit::from_f32(10.0);
        let b = LayoutUnit::from_f32(20.0);

        assert_eq!(a + b, LayoutUnit::from_f32(30.0));
        assert_eq!(b - a, LayoutUnit::from_f32(10.0));
        assert!(b > a);
    }

    #[test]
    fn test_box_strut_operations() {
        let strut = BoxStrut {
            top: LayoutUnit::from_f32(5.0),
            right: LayoutUnit::from_f32(10.0),
            bottom: LayoutUnit::from_f32(5.0),
            left: LayoutUnit::from_f32(10.0),
        };

        assert_eq!(strut.inline_sum(), LayoutUnit::from_f32(20.0));
        assert_eq!(strut.block_sum(), LayoutUnit::from_f32(10.0));
    }
}
