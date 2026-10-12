# Pack import review (TSK-021, round 1)

- A duplicate check that goes through "was it added by this file?" misses a key that is already stored with
  identical content: both copies come out "unchanged". When a page says "a key twice in the file is a conflict",
  test it with a key that is already stored as well as with a new one.
- `toml::de::Error::message()` can hold a newline ("invalid array\nexpected `]`"). `trim_end` does not make it one
  line. Check this whenever a page says "the parser's message on one line".
- To review a branch that merged the release branch: diff from the merge's release parent (`git merge-base`), not
  from the commit the task started at. That way the merged commits are left out.
