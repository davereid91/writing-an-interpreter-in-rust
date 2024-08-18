Things we need to fix:

- Tests are a bit of a mess with match statements. test_if_else_expr especially.
- Do we need all the structs with token as a field. Can we make better use of an enum to do it?
- Can we remove the token clones for all the token_literal() methods?
- Tidy up the write! calls in tests
- In `parse_call_arguments`, why do we return an Option instead of the empty vec?

