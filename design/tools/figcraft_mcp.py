"""Minimal MCP client for `figcraft-cli mcp`, headless and confined to design/.

One process holds one FigCraft session: build, export and save in the same run.
See .agents/skills/figcraft-mcp/SKILL.md.

CLI usage: `python design/tools/figcraft_mcp.py tools` lists the tools;
otherwise each stdin line is {"tool": "...", "args": {...}}.
"""

import json
import os
import queue
import subprocess
import sys
import threading
from pathlib import Path
from typing import Any

DESIGN_DIR = Path(__file__).resolve().parents[1].as_posix()
DEFAULT_CLI = os.path.join(os.environ.get("ProgramFiles", r"C:\Program Files"), "ArtCraft", "FigCraft", "figcraft-cli.exe")
CLI = os.environ.get("FIGCRAFT_CLI", DEFAULT_CLI)


class FigCraft:
    def __init__(self) -> None:
        args = [CLI, "mcp", "--headless",
                "--automation-read-root", DESIGN_DIR, "--automation-write-root", DESIGN_DIR]
        self.proc = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        self.lines = queue.Queue()
        threading.Thread(target=lambda: [self.lines.put(line) for line in self.proc.stdout], daemon=True).start()
        self.next_id = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "doclip-design", "version": "1"}})
        self._send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def _send(self, message: dict[str, Any]) -> None:
        self.proc.stdin.write((json.dumps(message) + "\n").encode())
        self.proc.stdin.flush()

    def rpc(self, method: str, params: dict[str, Any], timeout: float = 90) -> dict[str, Any]:
        self.next_id += 1
        request_id = self.next_id
        self._send({"jsonrpc": "2.0", "id": request_id, "method": method, "params": params})
        while True:
            reply = json.loads(self.lines.get(timeout=timeout).decode("utf-8"))
            if reply.get("id") == request_id:
                return reply

    def call(self, tool: str, args: dict[str, Any]) -> str:
        """Returns the tool's text result, prefixed with "ERROR " on failure."""
        reply = self.rpc("tools/call", {"name": tool, "arguments": args})
        if "error" in reply:
            return "ERROR " + json.dumps(reply["error"])
        result = reply["result"]
        out = "".join(part.get("text", "[%s]" % part.get("type")) for part in result.get("content", []))
        return ("ERROR " if result.get("isError") else "") + out

    def tools(self) -> list[dict[str, Any]]:
        return self.rpc("tools/list", {})["result"]["tools"]

    def close(self) -> None:
        self.proc.terminate()


def main() -> None:
    session = FigCraft()
    try:
        if sys.argv[1:] == ["tools"]:
            for tool in session.tools():
                print("-", tool["name"], ":", tool.get("description", "")[:160])
            return
        for line in sys.stdin:
            if line.strip():
                request = json.loads(line)
                print(session.call(request["tool"], request.get("args", {}))[:4000])
    finally:
        session.close()


if __name__ == "__main__":
    main()
