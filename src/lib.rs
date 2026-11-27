#![forbid(unsafe_code)]
//! SigmaOS Apache Superset integration: chart and slice management.

use thiserror::Error;
use serde::{Deserialize, Serialize};

#[derive(Debug, Error)]
pub enum SupersetError {
    #[error("chart not found: {0}")]
    ChartNotFound(String),
    #[error("invalid datasource: {0}")]
    InvalidDatasource(String),
    #[error("permission denied: {0}")]
    PermissionDenied(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ChartType {
    Bar,
    Line,
    Pie,
    Table,
    BigNumber,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupersetChart {
    pub id: u32,
    pub title: String,
    pub chart_type: ChartType,
    pub datasource: String,
    pub query: String,
}

impl SupersetChart {
    pub fn new(id: u32, title: &str, chart_type: ChartType, datasource: &str, query: &str) -> Result<Self, SupersetError> {
        if datasource.is_empty() { return Err(SupersetError::InvalidDatasource("datasource cannot be empty".into())); }
        Ok(Self { id, title: title.to_string(), chart_type, datasource: datasource.to_string(), query: query.to_string() })
    }
}

pub struct SupersetManager {
    charts: Vec<SupersetChart>,
}

impl SupersetManager {
    pub fn new() -> Self { Self { charts: Vec::new() } }
    pub fn add_chart(&mut self, c: SupersetChart) { self.charts.push(c); }
    pub fn get_chart(&self, id: u32) -> Result<&SupersetChart, SupersetError> {
        self.charts.iter().find(|c| c.id == id)
            .ok_or_else(|| SupersetError::ChartNotFound(id.to_string()))
    }
    pub fn list_charts(&self) -> &[SupersetChart] { &self.charts }
    pub fn filter_by_type(&self, t: &ChartType) -> Vec<&SupersetChart> {
        self.charts.iter().filter(|c| &c.chart_type == t).collect()
    }
}

impl Default for SupersetManager { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_and_get_chart_aaa() {
        // Arrange
        let mut mgr = SupersetManager::new();
        let c = SupersetChart::new(1, "Sales by Region", ChartType::Bar, "sales_db", "SELECT region, SUM(sales) FROM orders GROUP BY region").unwrap();
        // Act
        mgr.add_chart(c);
        let retrieved = mgr.get_chart(1).unwrap();
        // Assert
        assert_eq!(retrieved.title, "Sales by Region");
        assert_eq!(retrieved.chart_type, ChartType::Bar);
    }
    #[test]
    fn test_filter_by_type_aaa() {
        // Arrange
        let mut mgr = SupersetManager::new();
        mgr.add_chart(SupersetChart::new(1, "Users", ChartType::BigNumber, "users_db", "SELECT COUNT(*) FROM users").unwrap());
        mgr.add_chart(SupersetChart::new(2, "Revenue", ChartType::Line, "fin_db", "SELECT date, revenue FROM finance").unwrap());
        mgr.add_chart(SupersetChart::new(3, "Active Users", ChartType::BigNumber, "users_db", "SELECT COUNT(*) FROM sessions").unwrap());
        // Act
        let big_numbers = mgr.filter_by_type(&ChartType::BigNumber);
        // Assert
        assert_eq!(big_numbers.len(), 2);
    }
    #[test]
    fn test_chart_not_found_aaa() {
        // Arrange
        let mgr = SupersetManager::new();
        // Act
        let result = mgr.get_chart(999);
        // Assert
        assert!(matches!(result, Err(SupersetError::ChartNotFound(_))));
    }
    #[test]
    fn test_invalid_datasource_aaa() {
        // Arrange / Act
        let result = SupersetChart::new(1, "Bad Chart", ChartType::Table, "", "SELECT 1");
        // Assert
        assert!(matches!(result, Err(SupersetError::InvalidDatasource(_))));
    }
}
