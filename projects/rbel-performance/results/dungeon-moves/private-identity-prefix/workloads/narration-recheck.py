"""Write the original document with a second, 500-format narration case."""
import sys
from pathlib import Path

source = Path(sys.argv[1]).read_text()
heading = "```rbel id=dungeon-format-multiline-narration example timing=format"
start = source.index(heading)
end = source.index("\n```", start) + len("\n```")
extra = source[start:end].replace(
    heading,
    "```rbel id=dungeon-format-multiline-narration-500 example timing=format calls=500",
    1,
)
Path(sys.argv[2]).write_text(source[:end] + "\n\n" + extra + source[end:])
