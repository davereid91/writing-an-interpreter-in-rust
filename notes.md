Things we need to fix:

- Tests are a bit of a mess with match statements. test_if_else_expr especially.
- Do we need all the structs with token as a field. Can we make better use of an enum to do it?
- Can we remove the token clones for all the token_literal() methods?
- Tidy up the write! calls in tests
- In `parse_call_arguments`, why do we return an Option instead of the empty vec?
- Can we get rid of some of the optionals in our AST nodes and put in proper error handling?
- Can we use only one boolean object? As shown on page 97
- Try to remove the clones
- Is there a better way we can do the Rc::clone stuff for Env in evaluator? For example, should we be doing fn(env: Env) or fn(env: &Env)
- Can we make strings report an error when we reach the end of input
- Can we make strings support character escaping?
- Can we make the HashLiteral actually use a HashMap instead of a Vec<(Expression, Expression)>
