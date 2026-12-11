//! Pagination — `PageRequest` et `Page<T>`.
//!
//! Identifié comme pattern transverse à plusieurs modules dans l'audit de
//! KoproGo (`application/dto/filters.rs`). Ajouté au kernel pour éviter la
//! duplication entre `koprogo-application`, `banko-application`, etc.

use serde::{Deserialize, Serialize};

/// Demande paginée. Convention 1-based pour `page` (cohérent avec UI usuelle).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PageRequest {
    pub page: u32,
    pub per_page: u32,
}

impl PageRequest {
    pub const MAX_PER_PAGE: u32 = 200;

    /// Construit une `PageRequest` en bornant les valeurs.
    #[must_use]
    pub fn new(page: u32, per_page: u32) -> Self {
        Self {
            page: page.max(1),
            per_page: per_page.clamp(1, Self::MAX_PER_PAGE),
        }
    }

    /// Offset SQL correspondant.
    #[must_use]
    pub const fn offset(&self) -> u64 {
        // page est ≥ 1 grâce au constructeur.
        (self.page as u64 - 1) * self.per_page as u64
    }

    /// Limit SQL correspondante.
    #[must_use]
    pub const fn limit(&self) -> u64 {
        self.per_page as u64
    }
}

impl Default for PageRequest {
    fn default() -> Self {
        Self::new(1, 50)
    }
}

/// Résultat paginé.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: u64,
}

impl<T> Page<T> {
    #[must_use]
    pub const fn new(items: Vec<T>, request: PageRequest, total: u64) -> Self {
        Self {
            items,
            page: request.page,
            per_page: request.per_page,
            total,
        }
    }

    #[must_use]
    pub fn total_pages(&self) -> u64 {
        if self.per_page == 0 {
            return 0;
        }
        let per_page = u64::from(self.per_page);
        self.total.div_ceil(per_page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_clamps_to_safe_bounds() {
        let r = PageRequest::new(0, 99_999);
        assert_eq!(r.page, 1);
        assert_eq!(r.per_page, PageRequest::MAX_PER_PAGE);
    }

    #[test]
    fn offset_and_limit_are_consistent() {
        let r = PageRequest::new(3, 50);
        assert_eq!(r.offset(), 100);
        assert_eq!(r.limit(), 50);
    }

    #[test]
    fn total_pages_rounds_up() {
        let page: Page<i32> = Page::new(vec![], PageRequest::new(1, 10), 25);
        assert_eq!(page.total_pages(), 3);
    }
}
