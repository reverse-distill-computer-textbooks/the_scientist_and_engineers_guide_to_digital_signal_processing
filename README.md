# The Scientist and Engineer’s Guide to Digital Signal Processing: study companion

An independent companion to Steven W. Smith’s book, first published in 1997 by California Technical Publishing. This guide pins the [author-maintained online edition’s contents](https://www.dspguide.com/pdfbook.htm) as checked December 12, 2026: 34 chapters and 195 immediate sections. The author’s section links are unnumbered; identifiers here such as 18.1 reflect their order, not numbering printed by Smith. The [original text and its permissible-use terms](https://www.dspguide.com/) remain separate. This repository contains original explanations, diagrams, review questions and code only.

Start at [the study map and lab](start.md) or [chapter index](CHAPTERS.md).

## Read locally

```sh
python3 -m http.server 8000
```

Open http://localhost:8000/. One manifest drives the searchable reader and the chapter index. The reader uses pinned CDN scripts. The [GitHub Pages URL](https://reverse-distill-computer-textbooks.github.io/the_scientist_and_engineers_guide_to_digital_signal_processing/) applies if deployed; Pages is not enabled by this repository.

## Run the lab

```sh
python3 examples/python/moving_average.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/rust/moving_average.rs -o /tmp/smith-avg
/tmp/smith-avg
rustc --edition=2021 --test examples/rust/moving_average.rs -o /tmp/smith-avg-test
/tmp/smith-avg-test
```

The Python and Rust models use exact integer sums and explicit divisors. Tests compare each window against direct resumming and the boxcar gain against a direct complex sum. The [license](LICENSE) applies to this original companion, not to Smith’s book or supplemental materials.
