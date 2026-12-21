import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def run(task):
    binary = shutil.which("claux")
    if not binary:
        raise SystemExit("Install claux on PATH")
    with tempfile.TemporaryDirectory() as cwd:
        config = Path(cwd) / "config.toml"
        config.write_text("""default_profile = "particle-1"
[providers.openrouter]
type = "openai"
name = "openrouter"
base_url = "https://openrouter.ai/api/v1"
protocol = "chat_completions"
api_key_env = "OPENROUTER_API_KEY"
[model_profiles.particle-1]
provider = "openrouter"
model = "particle-ai/particle-1"
""")
        try:
            response = subprocess.run(
                [binary, "--config", config, "--permission-gate", shutil.which("false"),
                 "-p", task], cwd=cwd, text=True, stdout=subprocess.PIPE, timeout=240)
        except subprocess.TimeoutExpired:
            raise SystemExit("Claux review timed out") from None
        if response.returncode:
            raise SystemExit(f"Claux exited with status {response.returncode}")
        return response.stdout


if __name__ == "__main__":
    print(run(sys.stdin.read()))
