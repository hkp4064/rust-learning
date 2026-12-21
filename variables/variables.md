By default, variables are **immutable**.

We can make them **mutable** by adding `mut` in front of the variable name.

---

Like immutable variables, constants are values that are bound to a name and are not allowed to change, but there are a few differences between constants and variables.

First, we aren’t allowed to use `mut` with constants. Constants aren’t just immutable by default—they’re always immutable.

We declare constants using the `const` keyword instead of the `let` keyword, and **the type of the value must be annotated**.

---

**Rust’s naming convention for constants is to use all uppercase with underscores between words.**

Ex: THREE_HOURS_IN_SECONDS

Constants are valid for the entire time a program runs, within the scope in which they were declared.

Naming hardcoded values used throughout our program as constants is useful in conveying the meaning of that value to future maintainers of the code. It also helps to have only one place in our code that we would need to change if the hardcoded value needed to be updated in the future.

---

We can declare a new variable with the same name as a previous variable.

The first variable is shadowed by the second, which means that the second variable is what the compiler will see when we use the name of the variable. In effect, the second variable overshadows the first, taking any uses of the variable name to itself until either it itself is shadowed or the scope ends.

Shadowing is different from marking a variable as `mut` because we’ll get a compile-time error if we accidentally try to reassign to this variable without using the `let` keyword. By using `let`, we can perform a few transformations on a value but have the variable be immutable after those transformations have completed.

The other difference between `mut` and shadowing is that because we’re effectively creating a new variable when we use the `let` keyword again, we can change the type of the value but reuse the same name. For example, say our program asks a user to show how many spaces they want between some text by inputting space characters, and then we want to store that input as a number:

```
    let spaces = "   ";
    let spaces = spaces.len();
```

The first `spaces` variable is a string type, and the second `spaces` variable is a number type. Shadowing thus spares us from having to come up with different names, such as `spaces_str` and `spaces_num`; instead, we can reuse the simpler `spaces` name. However, if we try to use `mut` for this, as shown here, we’ll get a compile-time error:

```
    let mut spaces = "   ";
    spaces = spaces.len();
```

The error says we’re not allowed to mutate a variable’s type.

