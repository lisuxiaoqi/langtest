/*
泛型参数一共有三种：LifetimeParam | TypeParam | ConstParam
泛型参数出现在以下场景：
    function
    结构体：struct, union, enum
    trait
    impl
    type alias
* */

/*
生命周期出现的必要场景:
⏺ fn 中
  只有一种必要场景：多个引用参数，返回值是其中一个引用，编译器无法推断来自哪个。
  fn longer<'a>(x: &'a str, y: &'a str) -> &'a str { ... }
  ---

  struct 中
  只有一种必要场景：字段是引用。
  struct Wrapper<'a> { data: &'a str }
  ---

  trait 中
  两种必要场景：
  1. 实现者持有外部引用，接口需要返回该引用（返回值比 self 活得更长）
  trait Named<'a> { fn name(&self) -> &'a str; }

  2. supertrait 引用了 'a
  trait Processor<'a>: Source<'a> { }
  ---

  共同本质
  'a 需要在当前层面的接口中对外暴露，编译器自己推断不出来。

 * */
