/*
 * 测试Once的使用
* */

use std::sync::Once;
use std::thread;

#[test]
fn test_once() {
    static INIT: Once = Once::new();

    //poison the INIT
    let h = thread::spawn(|| {
        INIT.call_once(|| {
            panic!("panic in once");
        });
    });
    println!("--result of thread:{}", h.join().is_ok());

    //poisoning propogates
    let h = thread::spawn(|| INIT.call_once(|| {}));
    println!("--result of thread:{}", h.join().is_ok());

    //use call_once_force to clear the poisoning
    let h = thread::spawn(|| {
        INIT.call_once_force(|state| {
            println!("--The OnceState is poisonedg:{}", state.is_poisoned());
        })
    });
    println!("--result of thread:{}", h.join().is_ok());

    //state are resetted
    let h = thread::spawn(|| INIT.call_once(|| {}));
    println!("--result of thread:{}", h.join().is_ok());
}
