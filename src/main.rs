#![allow(unused_must_use)] //忽略未使用的警告
#![allow(unused_imports)] //忽略未使用的導入警告
//use ferris_says::say; // from the previous step
//use std::io::{stdout, BufWriter};
//use std::io::{stdout, BufWriter, Write}; //If you need to use method flush(), you need to import Write
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::{self, Read};

use hello_world::math::add;
//use hello_world::store::KVStore;

fn day2_call() {
    /*
        x 是 執行期變數 → 會在函式被呼叫時配置記憶體。

        I 是 編譯期常數 → 編譯器在編譯時就把數值直接寫入程式碼，沒有額外記憶體配置。
    */
    let x = 10;
    let mut y = 3.14;
    const PI: f64 = 3.14159; // const必須指定型別, 不然會產生錯誤

    y += 1.0;
    //x +=1; //it will cause error, because x is not a mutable value

    println!("x = {}, y = {}, PI = {}", x, y, PI);
}

fn day3_call(num: i32) {
    //let num = 2;

    // if else
    if num > 0 {
        println!("Positive");
    } else if num < 0 {
        println!("Negative");
    } else {
        println!("Zero");
    }

    // match
    match num {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        _ => println!("Other"),
    }

    /*
        others type.
        這邊只表達呈現形式, key(patten)必須都要相同型別, 不可多種共用.
    */
    /*
    match num {
        1 => {
            let val = 1 * 10;
            if val > 10 {
                println!("false");
            } else {
                println!("true");
            }
            // 你還可以在這裡加其他動作
            println!("Done with case 1");
        },
        '2' => println!("Two"),
        "3" => println!("Three"),
        _ => println!("Other"),
    }
    */
}

#[cfg(feature = "test_calls")]
fn day3_1_call(num1: i32, num2: Option<i32>, num3: Option<i32>) {
    // unwrap_or就是採用預設值, 如果num2,num3是None的話
    let num2 = num2.unwrap_or(10);
    let num3 = num3.unwrap_or(20);

    // {}是佔位元, 會自行判定型別, 可以當成c裡面的print("%d",num1)的概念
    println!("num1={}, num2={}, num3={}", num1, num2, num3);
}

#[cfg(feature = "test_calls")]
fn day4_call() {
    // for
    for i in 1..=5 {
        println!("for: {}", i);
    }

    // while
    let mut j = 5;
    while j > 0 {
        println!("while: {}", j);
        j -= 1;
    }

    // loop
    let mut k = 1;
    loop {
        if k % 7 == 0 {
            println!("First divisible by 7: {}", k);
            break;
        }
        k += 1;
    }
}

#[cfg(feature = "test_calls")]
fn day5_call(name: String, age: i32, sex: &str) {
    let s = String::from("Hello");
    println!("{} {}, your age is {} and sex is {}", s, name, age, sex);
}

/*
    這邊 s.len() 其實就是一個 usize，所以直接當 return value。
    -> usize = 函式回傳型別是 usize（無號整數，專門給長度/索引用）

    s.len() 本身就是 usize，所以直接當回傳值

    Rust 用「最後一行無分號」代表回傳（省略 return）
    但 Rust idiomatic（慣用法）是省略 return，直接寫最後一行。

    usize = unsigned size type（無號整數，專門拿來表示長度、索引、容量）

    大小取決於 CPU 架構：

    在 32 位元系統：usize = u32 (32 位無號整數)

    在 64 位元系統：usize = u64 (64 位無號整數)

    👉 這樣設計的原因：保證你在程式裡用 usize 表示長度或索引時，一定夠大裝得下你的記憶體範圍。
*/
#[cfg(feature = "test_calls")]
fn calculate_length(s: &String) -> usize {
    s.len()
}

#[cfg(feature = "test_calls")]
fn change_string(s: &mut String) {
    s.push_str(", world!");
}

#[cfg(feature = "test_calls")]
fn day5_1_call() {
    let mut s = String::from("Hello");
    let len = calculate_length(&s);
    println!("Length: {}", len);

    change_string(&mut s);
    println!("Modified string: {}", s);

    /*
        let mut s1 = "Hello";
        這邊只代表s1可以被重新賦值，但不能修改內容。
        例如: s1.push_str(", world!"); 會報錯，因為字串字面量是不可變的。
        但如果是 String 類型，就可以修改內容。

    */
}

/*
fn add(a: i32, b: i32) -> i32 {
    a + b
}
#[cfg(test)]：條件編譯，表示這個 tests 模組 只會在測試時編譯，不會在正式執行 cargo run 時出現

mod tests { ... }：宣告一個子模組叫 tests

use super::*;：把外層模組的所有函式（這裡就是 add）引入到測試模組裡，這樣 tests 裡可以直接呼叫 add
*/

/*
#[cfg(test)]
mod tests {
    use super::*;

    /*
        #[test]：標記這是一個測試函式

        test_add_positive：測試名稱，隨意取，但通常以 test_ 開頭

        assert_eq!(...)：Rust 的 巨集 (macro)，檢查兩個值是否相等，不相等時測試失敗
    */
    #[test]
    fn test_add_positive() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_add_negative() {
        assert_eq!(add(-1, 1), 0);
    }
}
*/

fn day8_call() {
    // 這裡可以放一些額外的功能或測試
    let s1 = String::from("hello");

    // Move
    let s2 = s1;
    // println!("{}", s1); // ❌ 編譯錯誤，因為 s1 已被 move

    // Clone
    let s3 = s2.clone();
    println!("s2 = {}, s3 = {}", s2, s3);

    // Copy type
    let x = 10;
    let y = x; // 整數是 Copy，不會 move
    println!("x = {}, y = {}", x, y);
}

/*
    struct 是 Rust 的結構體，用來定義自訂的資料型別。
    不能存放除了資料型別以外的其他東西，例如方法或函式。
*/
struct RectangleA {
    width: u32,
    height: u32,
}

impl RectangleA {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn day9_call() {
    let rect = RectangleA {
        width: 30,
        height: 50,
    };
    println!("Area = {}", rect.area());
}

/*
    enum 是 Rust 的列舉型別，用來定義一組相關的變體。
    可以存放不同型別的資料，並且可以有方法。
    Up、Down、Left、Right 是四個變體。並不是保留字, 但不可以視為0,1,2,3等數字。
    這裡的 Direction 是一個列舉型別，表示方向。
    enum 的變體可以有不同的資料型別，但這裡的變體們都沒有資料。
*/

/*
    有定義到如果沒有使用的話, 會出現warning: unused enum variant `Direction::Up`
    這是因為 Rust 編譯器會檢查程式碼中
    是否有未使用的 enum 變體。
    如果有未使用的變體，會發出警告。
    這是為了幫助開發者保持程式碼乾淨
    並避免不必要的 enum 變體。
    如果你確定這些變體會在未來使用，可以忽略這個警告。
    如果不需要這些變體，可以考慮刪除它們.
*/
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn move_player(dir: Direction) {
    match dir {
        Direction::Up => println!("Move Up"),
        Direction::Down => println!("Move Down"),
        Direction::Left => println!("Move Left"),
        Direction::Right => println!("Move Right"),
    }
}

fn day10_call() {
    move_player(Direction::Up);
    move_player(Direction::Down);
    move_player(Direction::Left);
    move_player(Direction::Right);

    let numbers = vec![10, 20, 30];
    let first = numbers.get(0);

    /*
        Option<T> 有兩種變體：Some(val) 表示有值，None 表示沒有值。
        first 是 Option<&i32>，可能有值也可能沒有值。
        使用 match 對 Option<T> 進行模式匹配可以安全處理兩種情況：

        Some(val) → 打印值

        None → 打印 "Empty list"

        這種寫法比直接用 unwrap() 更安全，強制處理所有可能情況。
        _ 是通配符，用來匹配其他情況（在 Option 中就是 None）。
    */
    match first {
        Some(val) => println!("First number: {}", val),
        None => println!("Empty list"),
    }
}

fn day11_call() {
    let number = Some(5);

    match number {
        Some(val) => println!("Got: {}", val),
        None => println!("No value"),
    }

    /*
        if let 是一種簡化的模式匹配語法，用來處理 Option<T> 或 Result<T, E> 等類型。
        它只關心某個特定的變體（這裡是 Some(val)），如果匹配成功，就執行對應的程式碼塊。
        如果沒有匹配到，則不執行任何操作。

        這樣可以讓程式碼更簡潔，尤其是當你只關心某個變體時。
        這裡的 Some(val) 就是匹配到有值的情況
        如果 number 是 Some(5)，就會打印 "if let: 5"；
        如果 number 是 None，則不會打印任何東西。
        這樣的寫法比 match 更簡潔，尤其是當你只關心某個變體時。
    */
    // if let 簡化
    if let Some(val) = number {
        println!("if let: {}", val);
    }
}

/*
    'a 是一個生命週期參數，表示這個函式的輸入參數和返回值都必須有相同的生命週期。
    這樣可以確保返回的引用不會比輸入的引用活得更久。
    這是 Rust 的生命週期系統的一部分，用來確保引用的安全性。
    這個函式接受兩個字串切片 s1 和 s2，
    返回一個生命週期為 'a 的字串切片，表示這個返回的引用至少和輸入的引用一樣長。
    這樣可以確保返回的引用不會比輸入的引用活得更久，從而避免懸垂引用的問題。
*/

fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() { s1 } else { s2 }
}

fn day12_call() {
    let a = "Hello";
    let b = "Hi";
    println!("Longest = {}", longest(a, b));
}

/*
    vec!：巨集，用來創建動態大小的陣列（Vector），可以隨時增減元素。

    array：固定大小的陣列，大小不可變。

    HashMap：鍵值對集合，用來存儲和查找資料。

    在範例中，HashMap 用來計算字串中每個單詞出現的次數：

    HashMap::new() 創建空 HashMap

    entry(key).or_insert(0) 插入鍵值對，若鍵不存在，初始值為 0

    *count += 1 增加單詞計數
*/

fn day13_call() {
    // Vec
    let numbers = vec![1, 2, 3, 4, 5];
    let sum: i32 = numbers.iter().sum();
    println!("Sum = {}", sum);

    // HashMap
    let text = "hello world hello rust";
    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        /*
            白話說明就是當map中沒有這個word的key時，就插入一個key為word，value為0的鍵值對。
            如果已經有這個key了，就不做任何事，直接返回這個key的值。
            這樣就可以避免重複插入相同的key
            or_insert(0) 的意思是如果沒有這個 key，就插入0.
        */
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{:?}", map);

    /*
    let words = vec!["apple", "banana", "apple", "orange", "banana"];
    let mut counts = HashMap::new();

    for word in words {
        let count = counts.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{:?}", counts);

    let mut map = HashMap::new();
    let count = map.entry("apple").or_insert_with(|| expensive_computation());
    *count += 1;

    let mut map = HashMap::new();
    map.insert("apple", 2);
    map.entry("apple").and_modify(|v| *v += 3); // apple => 5
    map.entry("banana").and_modify(|v| *v += 1); // banana 不存在，不做事

    let mut map = HashMap::new();
    map.entry("apple")
    .and_modify(|v| *v += 1)
    .or_insert(1); // 若不存在則插入 1
    */
}

/*
    HashMap 的 entry 方法用來獲取或插入鍵值對，返回 Entry 枚舉：

        Occupied → 鍵已存在，可訪問對應值

        Vacant → 鍵不存在，可插入新值

    常用方法：

        or_insert(value) → 若鍵不存在，插入 value，返回對應值

        or_insert_with(|| …) → 若鍵不存在，呼叫閉包生成值並插入

        or_default() → 若鍵不存在，插入值的默認值

    這樣可以方便安全地操作鍵值對，避免手動檢查是否存在。

    核心重點

    map.entry(key).or_insert(0) 返回的是 對應值的 mutable reference，所以 *count += 1 直接改的是 map 裡的值，不需要再回存。

    entry + or_insert 是 Rust 安全又方便的方式來處理「存在就修改，不存在就插入初始值」的模式。
*/
fn day14_call() {
    let text = "hello rust world rust hello";

    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("Word counts: {:?}", map);
    println!("Total words: {}", text.split_whitespace().count());
}

fn read_file(filename: &str) -> Result<String, io::Error> {
    let mut f = File::open(filename)?;
    let mut contents = String::new();
    f.read_to_string(&mut contents)?;
    Ok(contents)
}

fn day15_call() {
    match read_file("example.txt") {
        Ok(text) => println!("File contents:\n{}", text),
        Err(e) => println!("Error: {}", e),
    }
}

#[derive(Debug)]
enum MyError {
    InvalidInput,
    #[allow(dead_code)]
    IoError(io::Error),
}

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MyError::InvalidInput => write!(f, "Invalid input"),
            MyError::IoError(e) => write!(f, "IO error: {}", e),
        }
    }
}

fn do_something(input: i32) -> Result<i32, MyError> {
    if input < 0 {
        //類似throw new Error("Invalid input")
        Err(MyError::InvalidInput)
    } else {
        Ok(input * 2)
    }
}

fn day16_call() {
    match do_something(-1) {
        Ok(val) => println!("Result = {}", val),
        Err(e) => println!("Error: {}", e),
    }
}

mod math;
fn day17_call() {
    let sum = math::add(2, 3);
    let diff = math::sub(5, 2);
    println!("Sum: {}, Diff: {}", sum, diff);
}

/*
    類似java中的interface, Rust 的 trait 定義了一組方法簽名，
    任何類型都可以實現這些方法。
    這樣可以實現多態性，讓不同類型可以被當作同一類型來處理。
*/
trait Shape {
    fn area(&self) -> f64;
}

struct Rectangle {
    width: f64,
    height: f64,
}
struct Circle {
    radius: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.radius * self.radius
    }
}

fn day18_call() {
    let r = Rectangle {
        width: 3.0,
        height: 4.0,
    };
    let c = Circle { radius: 2.0 };
    println!("Rectangle area: {}", r.area());
    println!("Circle area: {}", c.area());
}

/*
    泛型函式，接受任何實現了 PartialOrd 和 Copy trait 的類型。
    PartialOrd 用來比較大小，Copy 用來複製值。
    這樣可以讓函式適用於多種不同的類型，而不需要重複寫相同的邏輯。
    這個函式接受一個切片 list，返回其中最大的元素。
    使用泛型 T 來表示元素類型，並且要求 T 實現

    &[T]：表示一個切片，包含多個 T 類型的元素。 屬於借用.
*/
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut max = list[0]; // 假設第一個元素是最大的
    // 遍歷切片中的每個元素
    // 這裡的 &item 是借用，因為我們不需要修改原始切片，只需要讀取它的值。
    // 這樣可以避免不必要的複製，提高效能。
    for &item in list {
        if item > max {
            max = item;
        }
    }
    max
}
fn day19_call() {
    let nums = [3, 5, 2, 8];
    let floats = [1.2, 3.4, 0.5];
    println!("Largest num: {}", largest(&nums));
    println!("Largest float: {}", largest(&floats));
}

/*
    使用迭代器和閉包來處理集合。
    這裡的 map 用來平方每個元素，filter 用來過濾大於 10 的元素。
    最後 collect 將結果收集到一個新的 Vec 中。
*/
fn day20_call() {
    let numbers = vec![1, 2, 3, 4, 5];
    let result: Vec<i32> = numbers.iter().map(|x| x * x).filter(|x| *x > 10).collect();
    println!("{:?}", result); // [16, 25]
}

use std::env;
fn day21_call() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        println!("Usage: calc add|sub num1 num2");
        return;
    }

    let op = &args[1];
    let a: i32 = args[2].parse().unwrap();
    let b: i32 = args[3].parse().unwrap();

    match op.as_str() {
        "add" => println!("{}", a + b),
        "sub" => println!("{}", a - b),
        _ => println!("Unknown operation"),
    }
}

use tokio::time::{Duration, sleep};
#[cfg(feature = "test_calls")]
async fn say_hello() {
    sleep(Duration::from_secs(1)).await;
    println!("say_hello: Hello async");
}
#[cfg(feature = "test_calls")]
async fn day22_call() {
    sleep(Duration::from_secs(1)).await;
    println!("day22_call: Hello async");
}

use reqwest;
#[cfg(feature = "test_calls")]
#[tokio::main]
async fn day23_call() -> Result<(), reqwest::Error> {
    let res = reqwest::get("https://www.rust-lang.org").await?;
    let body = res.text().await?;
    println!("{}", &body[..200]);
    Ok(())
}

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/*
匯入 Tokio 提供的 非阻塞 TCP 與 非阻塞 IO 操作。
TcpListener 用來監聽 TCP 連線。
AsyncReadExt / AsyncWriteExt 提供 .read()、.write_all() 等 async 方法。

#[tokio::main]：建立 Tokio runtime，允許在 main 裡 .await。
回傳 std::io::Result<()>，方便使用 ? 處理錯誤。

綁定本機 127.0.0.1:8080 端口，等待 TCP 連線。
.await? 是 async 操作，完成後返回 listener，若失敗會 propagate error。

無窮迴圈，不斷等待新的 client 連線。
listener.accept().await：
    等待 client 連線（非阻塞）。
    成功後回傳 (socket, addr)，我們只取 socket，忽略地址 _。



tokio::spawn：在 Tokio runtime 開一個獨立非阻塞任務去處理這個 client，避免阻塞其他連線。
內部邏輯：
    建立 1024 bytes 緩衝區 buf。
    socket.read(&mut buf).await 讀 client 發來的資料。
    回傳實際讀到的位元組數 n。
    socket.write_all(&buf[..n]).await 將剛剛讀到的資料 原封不動寫回 client。
因為使用 async move，每個連線都有自己的 socket 和 buffer。
*/
#[cfg(feature = "test_calls")]
#[tokio::main]
async fn day24_call() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Server running on 127.0.0.1:8080");

    loop {
        let (mut socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            let mut buf = [0u8; 1024];
            let n = socket.read(&mut buf).await.unwrap();
            socket.write_all(&buf[..n]).await.unwrap();
        });
    }
}

use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug)]
struct User {
    name: String,
    age: u8,
}

fn day25_call() {
    let user = User {
        name: "Alice".to_string(),
        age: 30,
    };
    let json = serde_json::to_string(&user).unwrap();
    println!("JSON: {}", json);

    let parsed: User = serde_json::from_str(&json).unwrap();
    println!("Parsed: {:?}", parsed);
}

use std::thread;
fn day26_call() {
    let mut handles = vec![];

    for i in 0..5 {
        let handle = thread::spawn(move || {
            println!("Thread {} is running", i);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}

use std::sync::mpsc;
fn day27_call() {
    /*
    建立一個 channel，回傳一個 tx（sender）和 rx（receiver）。

    有發送者都可以 .send()，消費者用 .recv() 接收。
    */
    let (tx, rx) = mpsc::channel();

    /*
    這個迴圈做了以下幾件事：
    i 會依序是 0,1,2。
    tx.clone() → 每個 thread 都得到自己的 sender clone（因為原本的 tx 不能直接跨 thread 移動）。
    thread::spawn(move || { ... }) → 創建一個新的執行緒。
    執行緒內：
    */
    for i in 0..7 {
        let tx = tx.clone();
        thread::spawn(move || {
            /*
                將 i*2 發送到 channel。
                unwrap() 保證如果 channel 被關閉會 panic（這裡不會發生）。
                注意：thread 的執行順序不保證，所以收到的訊息順序可能是亂序。
            */
            tx.send(i * 2).unwrap();
        });
    }

    /*
    這裡是 單一 consumer。

    rx.recv() 會阻塞，直到有資料送進 channel。

    循環三次，接收三個訊息並印出。
    */
    for _ in 0..7 {
        let val = rx.recv().unwrap();
        println!("Received: {}", val);
    }
}

use std::sync::{Arc, Mutex};
/*
struct KVStore {
    map: Mutex<HashMap<String, String>>,
}

impl KVStore {
    fn new() -> Self {
        KVStore { map: Mutex::new(HashMap::new()) }
    }

    fn set(&self, key: String, value: String) {
        self.map.lock().unwrap().insert(key, value);
    }

    fn get(&self, key: &str) -> Option<String> {
        self.map.lock().unwrap().get(key).cloned()
    }
}

fn day28_call() {
    let store = Arc::new(KVStore::new());

    let mut handles = vec![];
    for i in 0..3 {
        let s = store.clone();
        handles.push(thread::spawn(move || {
            s.set(format!("key{}", i), format!("val{}", i));
        }));
    }

    for h in handles { h.join().unwrap(); }

    for i in 0..3 {
        println!("key{} = {:?}", i, store.get(&format!("key{}", i)));
    }
}
*/

/*
    跟day28_call類似, 只是這邊沒有使用多執行緒.
*/
mod store; // 導入 store.rs

//use store::KVStore;
use hello_world::store::KVStore; // 從 lib 引入
fn day29_call() {
    let mut store = KVStore::new();
    store.set("key".into(), "value".into());
    println!("{:?}", store.get("key"));
}

fn day30_call() {
    // 這裡可以放一些額外的功能或測試
    println!("Day 30 call");
}

fn main() {
    //println!("Hello, world!");
    /*
    let stdout = stdout();
    let message = String::from("Hello fellow Rustaceans!");
    let width = message.chars().count();

    let mut writer = BufWriter::new(stdout.lock());
    say(&message, width, &mut writer).unwrap();
    */

    //If you need to flush writer content right now.
    //writer.flush().unwrap(); // <- 立刻 flush

    day2_call();
    day3_call(3);

    /*
        Option<T> 有兩種變體：
        Some(value) → 有值
        None → 沒值

    */
    /*
        概念上跟#ifdef 1類似, 只是這邊1就變成feature = "test_calls", test_Calls可以自定義名稱.
        但是要在Cargo.toml的[features]標籤下添加test_Calls = []
    */
    #[cfg(feature = "test_calls")]
    day3_1_call(10, None, None);

    #[cfg(feature = "test_calls")]
    day3_1_call(10, Some(11), None);

    #[cfg(feature = "test_calls")]
    day3_1_call(10, Some(11), Some(12));

    #[cfg(feature = "test_calls")]
    day4_call();

    #[cfg(feature = "test_calls")]
    day5_call("Bill".to_string(), 12, "male");

    #[cfg(feature = "test_calls")]
    day5_1_call();

    day8_call();

    day9_call();

    day10_call();

    day11_call();

    day12_call();

    day13_call();

    day14_call();

    day15_call();
    day16_call();
    day17_call();
    day18_call();
    day19_call();
    day20_call();
    day21_call(); //cargo run -- add 10 12

    /*
        async 函式需要在 Tokio 的運行時環境中執行。
        這裡使用 tokio::runtime::Runtime 來創建一個運行時環境，
        並使用 block_on 方法來執行 async 函式
        block_on 會阻塞當前線程，直到 async 函式執行完成。
        這樣可以在同步程式碼中調用 async 函式
        注意：這裡的 tokio::runtime::Runtime 需要在 Cargo.toml 中添加 tokio 依賴。
        例如：tokio = { version = "1.40", features = ["full"] }
        這樣就可以使用 Tokio 的完整功能，包括 async/await、時間處理等。

    */
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        #[cfg(feature = "test_calls")]
        say_hello().await;
        #[cfg(feature = "test_calls")]
        day22_call().await;
    });
    #[cfg(feature = "test_calls")]
    day23_call();

    #[cfg(feature = "test_calls")]
    day24_call();

    day25_call();
    day26_call();
    day27_call();
    //day28_call();
    day29_call();
    day30_call();
}
