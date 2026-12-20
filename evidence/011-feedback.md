# Apply trusted votes to outgoing association weights

make lint test live-feedback live-mcp passed. A single positive vote shifted the two branches from equal activation to 1.25 versus 1. Replacing that vote with a negative vote reduced the weight to 0.75. Deleting the replacement restored 1.25. Invalid votes and self-votes were rejected.
