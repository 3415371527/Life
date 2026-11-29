//! cellflesh —— 「细胞长成血肉」（开放式进化，终态目标）。
//!
//! 架构（PREREGISTRATION-CELL-TO-FLESH v8 §2）已拆三独立 crate：
//! - `cellflesh-types`：Genome / CellState / Neighborhood / CellBalance / Offspring（substrate 可见，零依赖）。
//! - `cellflesh-substrate`：tick / replicate / develop（只依赖 types，拿不到 Grid/Ledger，K0a）。
//! - `cellflesh-harness`：Grid / Ledger / 固定物理（注入/扩散/代谢/衰变/辐射突变），只做守恒结算。
//!
//! 本模块薄封装，向 `life` 其余代码 re-export harness 的全部（harness 已 re-export types + substrate）。

pub use cellflesh_harness::*;
