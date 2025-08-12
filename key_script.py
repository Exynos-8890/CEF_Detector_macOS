#!/usr/bin/env python3
import os
import plistlib
import subprocess
from pathlib import Path

# 要扫描的应用路径
SEARCH_PATHS = [
    "/Applications",
    str(Path.home() / "Applications")
]

def get_app_size(app_path):
    """返回应用占用的磁盘大小（MB）"""
    try:
        size_bytes = int(subprocess.check_output(["du", "-sk", app_path]).split()[0]) * 1024
        return size_bytes / (1024 * 1024)  # MB
    except Exception:
        return 0

def detect_app_type(app_path):
    """检测应用类型，返回类型字符串或 None"""
    frameworks_path = os.path.join(app_path, "Contents", "Frameworks")
    resources_path = os.path.join(app_path, "Contents", "Resources")
    plist_path = os.path.join(app_path, "Contents", "Info.plist")

    # 关键字定义
    KEYWORDS = [
        ("Mini Electron", b"MINI_ELECTRON"),
        ("Mini Blink", b"MINI_BLINK"),
        ("Electron", b"ELECTRON"),
        ("Electron", b"ELECTRON2"),
        ("NWJS", b"NWJS"),
        ("CefSharp", b"CEF_SHARP"),
        ("CEF", b"LIBCEF"),
    ]

    # 方法 1: Electron Framework.framework
    if os.path.exists(os.path.join(frameworks_path, "Electron Framework.framework")):
        return "Electron"

    # 方法 2: 检查资源文件内容
    for fname in ["app.asar", "package.nw", "nwjs.app", "cef.pak", "libcef.dll"]:
        fpath = os.path.join(resources_path, fname)
        if os.path.exists(fpath):
            try:
                with open(fpath, "rb") as f:
                    data = f.read(4096)  # 只读前 4KB
                    for type_name, key in KEYWORDS:
                        if key in data:
                            return type_name
            except Exception:
                pass

    # 方法 3: Info.plist
    if os.path.exists(plist_path):
        try:
            with open(plist_path, "rb") as f:
                plist_data = plistlib.load(f)
                exec_name = plist_data.get("CFBundleExecutable", "").lower()
                if "electron" in exec_name:
                    return "Electron"
                if "nwjs" in exec_name:
                    return "NWJS"
                if "cef" in exec_name:
                    return "CEF"
        except Exception:
            pass

    # 方法 4: Frameworks 目录下是否有 cef/libcef
    if os.path.exists(os.path.join(frameworks_path, "libcef.framework")):
        return "CEF"
    if os.path.exists(os.path.join(frameworks_path, "CefSharp.framework")):
        return "CefSharp"

    return None

def scan_for_apps():
    results = []
    for search_path in SEARCH_PATHS:
        if os.path.exists(search_path):
            for root, dirs, files in os.walk(search_path):
                for name in dirs:
                    if name.endswith(".app"):
                        app_path = os.path.join(root, name)
                        app_type = detect_app_type(app_path)
                        if app_type:
                            size_mb = get_app_size(app_path)
                            results.append((app_path, app_type, size_mb))
                # 不递归进 .app 里面，避免重复扫描
                dirs[:] = [d for d in dirs if not d.endswith(".app")]
    return results

if __name__ == "__main__":
    apps = scan_for_apps()

    if not apps:
        print("没有找到 Electron/NWJS/CEF 等应用。")
    else:
        # 汇总每种类型的数量和体积
        type_stats = {}
        for _, app_type, size in apps:
            if app_type not in type_stats:
                type_stats[app_type] = {'count': 0, 'size': 0.0}
            type_stats[app_type]['count'] += 1
            type_stats[app_type]['size'] += size

        print("\n========== 浏览器类型应用统计 ==========")
        for t, stat in type_stats.items():
            print(f"{t:<12}: {stat['count']} 个，总体积 {stat['size']:.1f} MB")

        print("\n========== 详细应用列表 ==========")
        print(f"{'类型':<12} {'体积(MB)':>10} 路径")
        print("-" * 60)
        for path, app_type, size in sorted(apps, key=lambda x: (-x[2], x[1])):
            print(f"{app_type:<12} {size:>10.1f} {path}")

        # 统计所有浏览器框架文件体积总和
        def get_framework_size(app_path, app_type):
            frameworks_path = os.path.join(app_path, "Contents", "Frameworks")
            resources_path = os.path.join(app_path, "Contents", "Resources")
            total = 0.0
            if app_type == "Electron":
                fw = os.path.join(frameworks_path, "Electron Framework.framework")
                if os.path.exists(fw):
                    try:
                        size_bytes = int(subprocess.check_output(["du", "-sk", fw]).split()[0]) * 1024
                        total += size_bytes / (1024 * 1024)
                    except Exception:
                        pass
            elif app_type == "CEF":
                fw = os.path.join(frameworks_path, "libcef.framework")
                if os.path.exists(fw):
                    try:
                        size_bytes = int(subprocess.check_output(["du", "-sk", fw]).split()[0]) * 1024
                        total += size_bytes / (1024 * 1024)
                    except Exception:
                        pass
                dll = os.path.join(resources_path, "libcef.dll")
                if os.path.exists(dll):
                    try:
                        size_bytes = int(subprocess.check_output(["du", "-sk", dll]).split()[0]) * 1024
                        total += size_bytes / (1024 * 1024)
                    except Exception:
                        pass
            elif app_type == "CefSharp":
                fw = os.path.join(frameworks_path, "CefSharp.framework")
                if os.path.exists(fw):
                    try:
                        size_bytes = int(subprocess.check_output(["du", "-sk", fw]).split()[0]) * 1024
                        total += size_bytes / (1024 * 1024)
                    except Exception:
                        pass
            elif app_type == "NWJS":
                nw = os.path.join(resources_path, "nwjs.app")
                if os.path.exists(nw):
                    try:
                        size_bytes = int(subprocess.check_output(["du", "-sk", nw]).split()[0]) * 1024
                        total += size_bytes / (1024 * 1024)
                    except Exception:
                        pass
                pkg = os.path.join(resources_path, "package.nw")
                if os.path.exists(pkg):
                    try:
                        size_bytes = int(subprocess.check_output(["du", "-sk", pkg]).split()[0]) * 1024
                        total += size_bytes / (1024 * 1024)
                    except Exception:
                        pass
            elif app_type == "Mini Electron":
                fw = os.path.join(frameworks_path, "Electron Framework.framework")
                if os.path.exists(fw):
                    try:
                        size_bytes = int(subprocess.check_output(["du", "-sk", fw]).split()[0]) * 1024
                        total += size_bytes / (1024 * 1024)
                    except Exception:
                        pass
            elif app_type == "Mini Blink":
                pass
            return total

        total_framework_size = 0.0
        for app_path, app_type, _ in apps:
            total_framework_size += get_framework_size(app_path, app_type)

        print(f"\n========== 所有浏览器框架文件体积总和 ==========")
        print(f"{total_framework_size:.1f} MB")
