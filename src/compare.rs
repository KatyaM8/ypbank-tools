use crate::Transaction;
use std::fmt;

/// Первое найденное различие между двумя списками транзакций.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparisonDifference {
    /// Позиция транзакции, начиная с единицы.
    pub position: usize,
    /// Имя различающегося поля.
    pub field: &'static str,
    /// Значение в первом списке.
    pub left_value: String,
    /// Значение во втором списке.
    pub right_value: String,
}

impl fmt::Display for ComparisonDifference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.field == "count" {
            write!(
                f,
                "Количество транзакций отличается: {} != {}",
                self.left_value, self.right_value
            )
        } else {
            write!(
                f,
                "Транзакции отличаются на позиции {}: {}: {} != {}",
                self.position, self.field, self.left_value, self.right_value
            )
        }
    }
}

/// Сравнивает два списка по порядку и возвращает первое различие.
pub fn compare_transactions(
    left: &[Transaction],
    right: &[Transaction],
) -> Result<(), ComparisonDifference> {
    for (index, (left_item, right_item)) in left.iter().zip(right.iter()).enumerate() {
        let position = index + 1;

        if left_item.date != right_item.date {
            return Err(difference(
                position,
                "date",
                &left_item.date,
                &right_item.date,
            ));
        }
        if left_item.category != right_item.category {
            return Err(difference(
                position,
                "category",
                &left_item.category,
                &right_item.category,
            ));
        }
        if left_item.kind != right_item.kind {
            return Err(difference(
                position,
                "kind",
                left_item.kind.as_str(),
                right_item.kind.as_str(),
            ));
        }
        if left_item.amount != right_item.amount {
            return Err(difference(
                position,
                "amount",
                &left_item.amount.to_string(),
                &right_item.amount.to_string(),
            ));
        }
    }

    if left.len() != right.len() {
        return Err(ComparisonDifference {
            position: left.len().min(right.len()) + 1,
            field: "count",
            left_value: left.len().to_string(),
            right_value: right.len().to_string(),
        });
    }

    Ok(())
}

fn difference(
    position: usize,
    field: &'static str,
    left_value: &str,
    right_value: &str,
) -> ComparisonDifference {
    ComparisonDifference {
        position,
        field,
        left_value: left_value.to_string(),
        right_value: right_value.to_string(),
    }
}
