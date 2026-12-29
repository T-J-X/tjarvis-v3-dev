"""Offline V3 provider fixture. Run only inside the pinned, network-disabled service image."""
import hashlib
import http.client
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import time


# Official Argos en↔fr / en↔de and MiniSBD files, see docs/ISOLATED_VALIDATION.md.
FILES = {
    "de.onnx": "00320fe47a79269bf4a85b4e3aa9a4b367fcc2528af23aa41cbad0203b35d1e7",
    "en.onnx": "6fa9f3a3b201687bd43e329b2b0736789efc97b37883b5b759b31988dca9f353",
    "fr.onnx": "f9392ffd67104d9d633c9254e5095048ce64da6a04212d3dc02940425f8c3af4",
    "translate-de_en-1_3.argosmodel": "becc2b0011f8249fcb89be9ecb75ba0d876b1fab93c28ee6ff0420936897d637",
    "translate-en_de-1_3.argosmodel": "6cd847f0c06c9c66013e6b0932e07fd54a6d90894659c02bf6c5247b72fb25b1",
    "translate-en_fr-1_9.argosmodel": "3a65ed83364f4e7b06e30f9dd823db1934899ed3ce839e63f46dc7b09dc797b4",
    "translate-fr_en-1_9.argosmodel": "3b3052fee6bb1e8e8e632a26a723eb2a2c7710dfe73ba61ffd9b83e85d4f14c1"
}


def require(condition, reason):
    if not condition:
        raise RuntimeError(reason)


def prepare():
    require({name for _, name in socket.if_nameindex()} == {"lo"}, "disconnect the provider fixture")
    require(Path("/app/VERSION").read_text().strip() == "1.11.0", "wrong service version")
    from argostranslate import package, settings

    require(not package.get_installed_packages(), "use a disposable, empty service home")
    root = Path("/tmp/models")
    for name, expected in FILES.items():
        with (root / name).open("rb") as source:
            require(hashlib.file_digest(source, "sha256").hexdigest() == expected, f"check {name}")
    for name in FILES:
        if name.endswith(".onnx"):
            target = settings.data_dir / "minisbd" / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes((root / name).read_bytes())
        else:
            package.install_from_path(root / name)
    require(len(package.get_installed_packages()) == 4, "incomplete model set")


def request(path, data=None):
    client = http.client.HTTPConnection("127.0.0.1", 5000, timeout=10)
    try:
        if data is None:
            client.request("GET", path)
        else:
            client.request("POST", path, json.dumps(data), {"Content-Type": "application/json"})
        response = client.getresponse()
        return response.status, json.loads(response.read())
    finally:
        client.close()


def qualify(service):
    deadline = time.monotonic() + 70
    while time.monotonic() < deadline:
        require(service.poll() is None, "image entrypoint exited before readiness")
        try:
            status, result = request("/languages")
            if status == 200:
                break
        except ConnectionRefusedError:
            pass
        time.sleep(0.25)
    else:
        raise RuntimeError("provider did not become ready")
    languages = {"en": "The cat is sleeping.", "fr": "Le chat dort.", "de": "Die Katze schläft."}
    expected = {"en": "cat", "fr": "chat", "de": "katze"}
    inventory = {item["code"]: set(item["targets"]) for item in result}
    print("Inventory", {k: sorted(v) for k, v in inventory.items()}, flush=True)
    require(set(inventory) == set(languages), "unexpected language inventory")
    for source, sentence in languages.items():
        for target in sorted(languages.keys() - {source}):
            require(target in inventory[source], "missing target")
            status, result = request(
                "/translate", {"q": sentence, "source": source, "target": target, "format": "text"}
            )
            print(source, target, status, flush=True)
            require(status == 200 and expected[target] in result["translatedText"].casefold(), "translation failed")
    sample = {"q": languages["en"], "source": "en", "target": "fr", "format": "text"}
    status, result = request("/translate", dict(sample, glossary={"cat": "V3Lynx"}))
    print("Glossary", status, flush=True)
    require(status == 200 and "v3lynx" in result["translatedText"].casefold(), "glossary did not apply")
    for invalid in ({"glossary": ["cat"]}, {"target": "zz"}):
        status, result = request("/translate", dict(sample, **invalid))
        require(status == 400 and "error" in result and "translatedText" not in result, "invalid request succeeded")
    status, result = request("/translate", sample)
    require(status == 200 and "chat" in result["translatedText"].casefold(), "glossary leaked across requests")
    print("All six directions, glossary isolation and rejection checks passed", flush=True)


if __name__ == "__main__":
    prepare()
    with subprocess.Popen(["./scripts/entrypoint.sh"], cwd="/app", start_new_session=True) as service:
        try:
            qualify(service)
        finally:
            if service.poll() is None:
                os.killpg(service.pid, signal.SIGTERM)
                try:
                    service.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(service.pid, signal.SIGKILL)
