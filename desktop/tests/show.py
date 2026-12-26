import base64, io, sys
from PIL import Image
i = Image.open(sys.argv[1]).convert("RGB")
i.thumbnail((900, 900))
o = io.BytesIO()
i.save(o, "JPEG", quality=45)
print("PICTURE", sys.argv[1].replace("\\", "/").split("/")[-1], base64.b64encode(o.getvalue()).decode(), flush=True)
