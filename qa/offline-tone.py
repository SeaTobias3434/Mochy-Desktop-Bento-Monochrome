import json
import math
import struct
import sys
import wave
from pathlib import Path

track_id = "qa440HzTone"
duration = 12
rate = 48000
track = Path(sys.argv[1]) / "Mochy" / "Downloads" / track_id
track.mkdir(parents=True)
audio = track / "audio"
one_second = b"".join(
    struct.pack("<h", round(8000 * math.sin(2 * math.pi * 440 * frame / rate)))
    for frame in range(rate)
)
with wave.open(str(audio), "wb") as output:
    output.setparams((1, 2, rate, 0, "NONE", "not compressed"))
    output.writeframes(one_second * duration)
song = {"id": track_id, "title": "QA tone 440 Hz", "artists": [],
        "thumbnail": "", "duration": duration}
(track / "track.json").write_text(json.dumps({
    "song": song, "bytes": audio.stat().st_size,
}))
