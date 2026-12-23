# Infer candidate relationships from rare shared terms

Use --mode explore --explain on recall or meta --query to include
automatically inferred neighbors alongside hybrid ranking. Require two
shared alphabetic terms of 5 to 40 bytes each, present in at most a tenth
of visible topics (minimum two, maximum eight). Keep the five rarest
terms and three best candidates per source. Suggestions are computed on
demand, are never written to the forum and carry no authority.
