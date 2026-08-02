/*
 * Continuation Defunctionalization把CPS中传递的函数，
 * 转化为状态转换：Enum + Dispatcher。
 * 把深度调用变为扁平化调用，且可以随时记录执行状态，手动保存调用栈
 *
 * 结合线程就明白：
 *  线程是依靠操作系统的任务切换，线程级别的并发是由操作系统来保存任务栈
 *  而无栈协程方案的没有栈，采用状态机切换，就是依靠Defunctionalization模拟
 * */

/*
 * fn add(n:i32, next:impl FnOnce(i32)){
 *  next(n+1);
 * }
 *
 * add(3, |k|{
 *  println!("{}", k);
 * });
 * */

//把以上CPS函数调用改成Defunctionalization模式
//

use crate::Continuation::*;

enum Continuation {
    Double(Box<Continuation>),
    Print(Box<Continuation>),
    Done,
}

fn apply(next: Continuation, n: i32) {
    match next {
        Double(next) => {
            double(*next, n);
        }
        Print(next) => {
            println!("{}", n);
            apply(*next, n);
        }
        Done => {}
    }
}

fn add(next: Continuation, n: i32) {
    apply(next, n + 1);
}

fn double(next: Continuation, n: i32) {
    apply(next, n * 2);
}

#[test]
fn test_defunc() {
    let print_state = Print(Box::new(Done));
    let double_state = Double(Box::new(print_state));
    add(double_state, 3);
}
