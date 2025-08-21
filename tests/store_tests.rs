use hello_world::store::KVStore;

#[test]
fn test_set_get() {
    let mut store = KVStore::new();
    store.set("foo".to_string(), "bar".to_string());
    assert_eq!(store.get("foo"), Some(&"bar".to_string()));
}
/*
cargo test --tests

--tests 只執行 tests/*.rs 目錄下的測試，不會執行 main.rs 的 0 tests

適合 Day 29 收尾
*/