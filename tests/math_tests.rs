use hello_world::math::add;

#[test]
fn test_add_positive() {
    assert_eq!(add(2, 3), 5);
}

#[test]
fn test_add_negative() {
    assert_eq!(add(-1, 1), 0);
}


/*
cargo test --tests

--tests 只執行 tests/*.rs 目錄下的測試，不會執行 main.rs 的 0 tests

適合 Day 29 收尾
*/