# Dustpan

Finds what eats a Windows drive, and cleans only what you confirm.

It looks for things that can be made again, such as Rust `target` folders,
`node_modules` and tool caches, and shows how big they are. It needs Python
3.9 or newer and nothing else.

## Use

    python -m dustpan scan D:\work        what could be cleaned there
    python -m dustpan clean D:\work       the same list, still changes nothing
    python -m dustpan clean D:\work --apply

Only the last one can clean. It shows a numbered list, you type the numbers,
it shows your choice again, and it goes on only when you type the words it
asks for. What you chose goes to the Recycle Bin.

## Tests

    python -m unittest

## License

MIT, see [LICENSE](LICENSE).
