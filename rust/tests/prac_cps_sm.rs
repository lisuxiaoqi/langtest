/*
 * Continuation Defunctionalization把CPS中传递的函数，
 * 转化为状态机：Enum + Dispatcher。
 * 把深度调用变为扁平化调用，且可以随时记录执行状态，手动保存调用栈
 *
 * prac_cps_defunc的例子实现了函数状态化，并提供了状态分发的函数apply。
 * 但状态之间的相互依赖逻辑是外部组装的, 且没有地方保存具体的状态值。
 * 需要进一步补全才是完整的状态机，一个完整的状态机包括：
 *  state相关的变量，即context信息
 *  当前状态
 *  状态转化逻辑
 *
 * */

use State::*;
enum State {
    Start,
    Add,
    Double,
    Print,
    Done,
}

enum Poll {
    Pending,
    Ready,
}

struct StateMachine {
    value: i32,
    state: State,
}

impl StateMachine {
    fn new(n: i32) -> Self {
        Self {
            value: n,
            state: Start,
        }
    }

    fn poll(&mut self) -> Poll {
        match self.state {
            Start => {
                self.state = Add;
                Poll::Pending
            }
            Add => {
                self.value += 1;
                self.state = Double;
                Poll::Pending
            }
            Double => {
                self.value *= 2;
                self.state = Print;
                Poll::Pending
            }
            Print => {
                println!("{}", self.value);
                self.state = Done;
                Poll::Pending
            }
            Done => Poll::Ready,
        }
    }
}

#[test]
fn test_defunc() {
    let mut sm = StateMachine::new(3);
    while let Poll::Pending = sm.poll() {}
}
