use crate::models::Lesson;

pub mod track01_zero;
pub mod track02_flow;
pub mod track03_memory;
pub mod track04_types;
pub mod track05_col_err;
pub mod track06_traits;
pub mod track07_func_mod;
pub mod track08_adv;
pub mod track09_crates;
pub mod track10_gui_cap;

pub fn all_lessons() -> Vec<Lesson> {
    let mut all = Vec::with_capacity(38);
    all.extend_from_slice(track01_zero::LESSONS);
    all.extend_from_slice(track02_flow::LESSONS);
    all.extend_from_slice(track03_memory::LESSONS);
    all.extend_from_slice(track04_types::LESSONS);
    all.extend_from_slice(track05_col_err::LESSONS);
    all.extend_from_slice(track06_traits::LESSONS);
    all.extend_from_slice(track07_func_mod::LESSONS);
    all.extend_from_slice(track08_adv::LESSONS);
    all.extend_from_slice(track09_crates::LESSONS);
    all.extend_from_slice(track10_gui_cap::LESSONS);
    all
}
