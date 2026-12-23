# Corpus format

One Markdown file per topic. Each item:

    ### <short claim or complaint>
    - source: <URL>
    - date: <when posted or released; "accessed 2026-12-23" for undated pages>
    - who: official | maintainer | developer | vendor
    - kind: complaint | request | workaround | tool | statement | source-code
    - evidence: "<short quote>" or the file and line read
    - weight: reactions, replies, downloads or stars, if any
    - note: what it means, marked "inferred" when it is

Rules: a claim comes from a page that was opened, never from a search result's summary alone (mark
"snippet only" if a page can't be opened). Record evidence against an idea as well as for it. Quotes under 25 words.
