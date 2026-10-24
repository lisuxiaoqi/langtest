/*
 * Newtype 是一种设计模式：通过包装已有类型创建一个独立的新类型，
 * 利用 Rust 的静态类型检查增强类型安全，同时通常不引入额外的运行时开销
* */
struct UserId(u64);
struct OrderId(u64);

fn get_order(id: OrderId) {}

#[test]
fn test_newtype() {
    let oid = OrderId(12);
    let uid = UserId(12);
    get_order(oid);
    //这里利用newtype避免传入uid，虽然本质uid和oid都是u64
    //get_order(uid);
}
