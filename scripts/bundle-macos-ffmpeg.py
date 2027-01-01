#!/usr/bin/env python3
"""Relocates Homebrew-installed ffmpeg and ffprobe into a self-contained
directory (<dest>/{bin,lib}) with zero /opt/homebrew or /usr/local dynamic
library references.

Compatible with macOS system Python 3.9+ (standard library only).
"""

import os
import shutil
import stat
import subprocess
import sys
from collections import deque


BINARIES = ["ffmpeg", "ffprobe"]
SYSTEM_PREFIXES = ("/usr/lib/", "/System/Library/")


def run(cmd, check=True, env=None):
    return subprocess.run(
        cmd,
        check=check,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        env=env,
    )


def brew_prefix():
    return run(["brew", "--prefix"]).stdout.strip()


def otool_deps(path):
    out = run(["otool", "-L", path]).stdout.splitlines()
    deps = []
    for line in out[1:]:
        line = line.strip()
        if not line:
            continue
        dep = line.split(" (", 1)[0].strip()
        if dep:
            deps.append(dep)
    return deps


def otool_rpaths(path):
    out = run(["otool", "-l", path]).stdout.splitlines()
    rpaths = []
    in_rpath = False
    for line in out:
        s = line.strip()
        if s.startswith("cmd LC_RPATH"):
            in_rpath = True
        elif s.startswith("cmd "):
            in_rpath = False
        elif in_rpath and s.startswith("path "):
            rp = s[len("path "):].split(" (", 1)[0].strip()
            if rp:
                rpaths.append(rp)
    return rpaths


def is_system_lib(dep):
    return dep.startswith(SYSTEM_PREFIXES)


def resolve_dep(dep, owner_orig_path, prefix, extra_search_dirs):
    if dep.startswith("/"):
        if os.path.exists(dep):
            return os.path.realpath(dep)
        return None

    owner_dir = os.path.dirname(owner_orig_path)
    candidates = []
    if dep.startswith("@loader_path/"):
        rel = dep[len("@loader_path/"):]
        candidates.append(os.path.normpath(os.path.join(owner_dir, rel)))
    elif dep.startswith("@executable_path/"):
        rel = dep[len("@executable_path/"):]
        candidates.append(os.path.normpath(os.path.join(owner_dir, rel)))
    elif dep.startswith("@rpath/"):
        rel = dep[len("@rpath/"):]
        for rp in otool_rpaths(owner_orig_path):
            rp_resolved = rp.replace("@loader_path", owner_dir).replace("@executable_path", owner_dir)
            candidates.append(os.path.normpath(os.path.join(rp_resolved, rel)))
        candidates.append(os.path.join(prefix, "lib", rel))
        for d in extra_search_dirs:
            candidates.append(os.path.join(d, rel))
        candidates.append(os.path.join(prefix, "lib", os.path.basename(rel)))

    for cand in candidates:
        if os.path.exists(cand):
            return os.path.realpath(cand)
    return None


def make_writable(path):
    st = os.stat(path)
    os.chmod(path, st.st_mode | stat.S_IWUSR)


def main():
    if len(sys.argv) != 2:
        sys.stderr.write("usage: bundle-macos-ffmpeg.py <dest-dir>\n")
        return 2

    dest = os.path.abspath(sys.argv[1])
    bin_dir = os.path.join(dest, "bin")
    lib_dir = os.path.join(dest, "lib")
    os.makedirs(bin_dir, exist_ok=True)
    os.makedirs(lib_dir, exist_ok=True)

    prefix = brew_prefix()
    opt_root = os.path.join(prefix, "opt")
    extra_search_dirs = []
    if os.path.isdir(opt_root):
        for name in os.listdir(opt_root):
            lib_sub = os.path.join(opt_root, name, "lib")
            if os.path.isdir(lib_sub):
                extra_search_dirs.append(lib_sub)

    copied_bins = {}
    for name in BINARIES:
        src = shutil.which(name, path=os.path.join(prefix, "bin"))
        if not src:
            raise RuntimeError("required Homebrew binary not found: %s" % name)
        real_src = os.path.realpath(src)
        dst = os.path.join(bin_dir, name)
        shutil.copy2(real_src, dst)
        make_writable(dst)
        os.chmod(dst, 0o755)
        copied_bins[dst] = real_src

    copied_libs = {}
    used_names = {}
    dep_rewrites = {}
    queue = deque()
    for dst_bin, orig_bin in copied_bins.items():
        queue.append((dst_bin, orig_bin, True))

    while queue:
        cur_dst, cur_orig, is_bin = queue.popleft()
        rewrites = []
        for dep in otool_deps(cur_orig):
            if is_system_lib(dep):
                continue
            if not is_bin and os.path.basename(dep) == os.path.basename(cur_dst):
                resolved_self = resolve_dep(dep, cur_orig, prefix, extra_search_dirs)
                if resolved_self == cur_orig:
                    continue
            resolved = resolve_dep(dep, cur_orig, prefix, extra_search_dirs)
            if not resolved:
                raise RuntimeError("cannot resolve dylib %s needed by %s" % (dep, cur_orig))
            if resolved in copied_libs:
                lib_dst = copied_libs[resolved]
            else:
                base = os.path.basename(resolved)
                if base in used_names and used_names[base] != resolved:
                    raise RuntimeError("conflicting dylib basename %s" % base)
                used_names[base] = resolved
                lib_dst = os.path.join(lib_dir, base)
                shutil.copy2(resolved, lib_dst)
                make_writable(lib_dst)
                os.chmod(lib_dst, 0o755)
                copied_libs[resolved] = lib_dst
                queue.append((lib_dst, resolved, False))

            lib_name = os.path.basename(lib_dst)
            new_dep = "@loader_path/../lib/" + lib_name if is_bin else "@loader_path/" + lib_name
            if dep != new_dep:
                rewrites.append((dep, new_dep))
        dep_rewrites[cur_dst] = rewrites

    for lib_dst in copied_libs.values():
        lib_name = os.path.basename(lib_dst)
        run(["install_name_tool", "-id", "@loader_path/" + lib_name, lib_dst])
        for old_dep, new_dep in dep_rewrites.get(lib_dst, []):
            run(["install_name_tool", "-change", old_dep, new_dep, lib_dst])

    for bin_dst in copied_bins:
        for old_dep, new_dep in dep_rewrites.get(bin_dst, []):
            run(["install_name_tool", "-change", old_dep, new_dep, bin_dst])

    all_macho = list(copied_libs.values()) + list(copied_bins.keys())
    for path in all_macho:
        run(["codesign", "--force", "--sign", "-", path])

    for path in all_macho:
        for dep in otool_deps(path):
            if dep.startswith("/opt/homebrew/") or dep.startswith("/usr/local/"):
                raise RuntimeError("unrelocated dependency %s in %s" % (dep, path))

    clean_env = {"PATH": "/usr/bin:/bin"}
    for name in BINARIES:
        res = run([os.path.join(bin_dir, name), "-version"], check=False, env=clean_env)
        if res.returncode != 0:
            raise RuntimeError("smoke test failed for %s: %s" % (name, res.stderr))

    sys.stderr.write(
        "bundle-macos-ffmpeg: relocated %d binaries and %d dylibs into %s\n"
        % (len(copied_bins), len(copied_libs), dest)
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
