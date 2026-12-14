# Programming in Prolog (1981): study guide

Original section-by-section notes for W. F. Clocksin and C. S. Mellish, *Programming in Prolog*, Springer-Verlag, 1981, ISBN 978-3-540-11046-0. The [first-edition front matter](https://link.springer.com/content/pdf/bfm:978-3-642-96661-3/1) fixes the order of the eleven chapters and nine historical appendices. The [chapter index](CHAPTERS.md) is generated with the searchable reader. The notes are not a reference for the 2003 ISO edition.

Run `python3 -m http.server 8000` from this directory and open http://localhost:8000 to read locally. Markdown rendering and highlighting use CDN assets. The repository is private and has no public Pages deployment.

## Run and test the labs

```sh
for lab in unify grammar; do
  python3 examples/python/$lab.py
  python3 examples/python/$lab.py --test
  rustc --edition 2021 examples/rust/$lab.rs -o /tmp/prolog-$lab
  /tmp/prolog-$lab
  rustc --edition 2021 --test examples/rust/$lab.rs -o /tmp/prolog-$lab-test
  /tmp/prolog-$lab-test
done
```

The [license](LICENSE) applies only to this guide's original text, examples, and diagram.
