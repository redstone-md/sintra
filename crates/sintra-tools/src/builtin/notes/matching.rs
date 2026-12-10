//! Finding an item by what the user said: "молока" finds "молоко", "Milk"
//! finds "milk". Russian endings change with case, so words that share all
//! but their last two letters match when no exact match exists.

/// Lower case, `ё` as `е`, single spaces.
pub(crate) fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace('ё', "е")
}

/// Words that do not name a list: "список покупок" and "покупки" are one.
const LIST_WORDS: [&str; 8] = [
    "список",
    "списке",
    "списка",
    "list",
    "my",
    "the",
    "мой",
    "моём",
];

/// The storage key of a list name: normalized, without filler words.
pub(crate) fn list_key(name: &str) -> String {
    let key = normalize(name)
        .split(' ')
        .filter(|word| !LIST_WORDS.contains(word))
        .collect::<Vec<_>>()
        .join(" ");
    if key.is_empty() { normalize(name) } else { key }
}

/// Whether two normalized texts differ only in a short ending.
fn close(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len() < 3 || b.len() < 3 {
        return false;
    }
    let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    common >= 3 && common + 2 >= a.len().max(b.len())
}

/// The index of the item `query` names: an exact match first, else the
/// only close one.
pub(crate) fn find<'a>(items: impl IntoIterator<Item = &'a str>, query: &str) -> Option<usize> {
    let query = normalize(query);
    let items: Vec<String> = items.into_iter().map(normalize).collect();
    if let Some(index) = items.iter().position(|item| *item == query) {
        return Some(index);
    }
    let mut close_ones = items
        .iter()
        .enumerate()
        .filter(|(_, item)| close(item, &query));
    match (close_ones.next(), close_ones.next()) {
        (Some((index, _)), None) => Some(index),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{find, list_key};

    #[test]
    fn inflected_and_differently_cased_items_are_found() {
        let items = ["Молоко", "хлеб", "яйца", "молоток"];
        assert_eq!(find(items, "молока"), Some(0));
        assert_eq!(find(items, "Хлеба"), Some(1));
        assert_eq!(find(items, "яйцо"), Some(2));
        assert_eq!(find(items, "молотки"), Some(3));
        assert_eq!(find(items, "масло"), None);
        assert_eq!(find(["milk", "milk chocolate"], "Milk"), Some(0));
        assert_eq!(list_key("Список  покупок"), "покупок");
        assert_eq!(find(["покупок"], &list_key("покупки")), Some(0));
        assert_eq!(list_key("shopping list"), "shopping");
    }
}
