"""Exercise an in-place edit as a forum user on the Ember-enabled fixture."""
import json
import urllib.request
from live import site

def edit(post_id, city):
    editor=site["editor"]
    url=f"http://127.0.0.1:4593/posts/{int(post_id)}.json"
    payload={"post":{"raw":f"Cortex v1 correct base=1\n\nParcel runs in {city}."}}
    request=urllib.request.Request(url,method="PUT",data=json.dumps(payload).encode(),
        headers={"Content-Type":"application/json","Api-Key":editor["key"],"Api-Username":editor["username"]})
    with urllib.request.urlopen(request,timeout=30) as response:
        assert response.status==200 and json.load(response)["post"]["id"]==post_id
