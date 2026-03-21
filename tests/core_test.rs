use todo::domain::priority::Priority;
use todo::domain::validation::validate_title;
use todo::domain::SortMode;
use todo::domain::TodoStatus;

#[test]
fn test_priority_to_char() {
    assert_eq!(Priority::new(1).to_char(), "S");
    assert_eq!(Priority::new(2).to_char(), "A");
    assert_eq!(Priority::new(3).to_char(), "B");
    assert_eq!(Priority::new(4).to_char(), "C");
    assert_eq!(Priority::new(5).to_char(), "");
    assert_eq!(Priority::new(6).to_char(), "");
    assert_eq!(Priority::new(0).to_char(), "");
}

#[test]
fn test_sort_mode_label() {
    assert_eq!(SortMode::Priority.label(), "priority");
    assert_eq!(SortMode::CreatedAt.label(), "created");
}

#[test]
fn test_sort_mode_toggle() {
    let mut mode = SortMode::Priority;
    mode.toggle();
    assert_eq!(mode, SortMode::CreatedAt);
    mode.toggle();
    assert_eq!(mode, SortMode::Priority);
}

#[test]
fn test_sort_mode_default() {
    let mode = SortMode::default();
    assert_eq!(mode, SortMode::Priority);
}

#[test]
fn test_priority_order_high_to_low() {
    let priorities = vec![1, 2, 3, 4, 5];
    let expected_chars = vec!["S", "A", "B", "C", ""];

    for (p, expected) in priorities.iter().zip(expected_chars.iter()) {
        assert_eq!(
            Priority::new(*p).to_char(),
            *expected,
            "priority {} should be {}",
            p,
            expected
        );
    }
}

#[test]
fn test_priority_cycling_order() {
    let priorities = vec![1, 2, 3, 4, 5];
    let expected_next_chars = vec!["A", "B", "C", "", "S"];

    for (i, &current) in priorities.iter().enumerate() {
        let prio = Priority::new(current);
        let next_prio = prio.next();
        assert_eq!(
            next_prio.to_char(),
            expected_next_chars[i],
            "Priority {} ({}) should cycle to {} but got {}",
            current,
            prio.to_char(),
            expected_next_chars[i],
            next_prio.to_char()
        );
    }
}

#[test]
fn test_validate_title_accepts_trimmed_input() {
    let title = validate_title("  ship feature  ").expect("title should be valid");
    assert_eq!(title, "ship feature");
}

#[test]
fn test_validate_title_rejects_empty() {
    let err = validate_title("   ").expect_err("empty title should be invalid");
    assert!(err.to_string().contains("Title cannot be empty"));
}

#[test]
fn test_todo_status_string_roundtrip() {
    assert_eq!(TodoStatus::Pending.as_str(), TodoStatus::PENDING);
    assert_eq!(TodoStatus::Completed.as_str(), TodoStatus::COMPLETED);
    assert_eq!(
        TodoStatus::from_status_str(TodoStatus::PENDING),
        Some(TodoStatus::Pending)
    );
    assert_eq!(
        TodoStatus::from_status_str(TodoStatus::COMPLETED),
        Some(TodoStatus::Completed)
    );
    assert_eq!(TodoStatus::from_status_str("unknown"), None);
}
