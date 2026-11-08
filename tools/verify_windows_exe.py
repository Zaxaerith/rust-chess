"""Read the EXE's embedded manifest using Windows activation-context APIs.
This does not load or execute the chess client or create a window.
"""
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import json
import sys
import struct
import xml.etree.ElementTree as ET

exe = Path(sys.argv[1] if len(sys.argv) > 1 else 'target/release/chess_rust.exe').resolve()
data = exe.read_bytes()
pe = struct.unpack_from('<I', data, 0x3c)[0]
assert data[pe:pe + 4] == b'PE\0\0'
assert struct.unpack_from('<H', data, pe + 4)[0] == 0x8664
section_count = struct.unpack_from('<H', data, pe + 6)[0]
optional_size = struct.unpack_from('<H', data, pe + 20)[0]
optional = pe + 24
assert struct.unpack_from('<H', data, optional)[0] == 0x20b
resource_rva, resource_size = struct.unpack_from('<II', data, optional + 112 + 16)
sections = [struct.unpack_from('<8sIIII', data, optional + optional_size + 40 * i)
            for i in range(section_count)]

def file_offset(rva):
    for name, virtual_size, virtual_address, raw_size, raw_address in sections:
        if virtual_address <= rva < virtual_address + max(virtual_size, raw_size):
            return raw_address + rva - virtual_address
    raise AssertionError(f'RVA outside sections: {rva:x}')

resource = file_offset(resource_rva)

def entries(offset):
    named, numbered = struct.unpack_from('<HH', data, resource + offset + 12)
    return [struct.unpack_from('<II', data, resource + offset + 16 + i * 8)
            for i in range(named + numbered)]

types = entries(0)
assert {3, 14, 24}.issubset({name for name, _ in types}), 'Missing icons or application manifest'
manifests = [(name, child) for name, child in types if name == 24]
assert len(manifests) == 1, manifests
names = entries(manifests[0][1] & 0x7fffffff)
assert len(names) == 1 and names[0][0] == 1, names
languages = entries(names[0][1] & 0x7fffffff)
assert len(languages) == 1, languages
payload_rva, payload_size = struct.unpack_from('<II', data, resource + languages[0][1])
payload_offset = file_offset(payload_rva)
xml = ET.fromstring(data[payload_offset:payload_offset + payload_size])
assert xml.find('.//{http://schemas.microsoft.com/SMI/2016/WindowsSettings}dpiAwareness').text == 'PerMonitorV2'

dependencies = xml.findall('{urn:schemas-microsoft-com:asm.v1}dependency/'
                          '{urn:schemas-microsoft-com:asm.v1}dependentAssembly/'
                          '{urn:schemas-microsoft-com:asm.v1}assemblyIdentity')
assert len(dependencies) == 1
dependency = dependencies[0].attrib
assert dependency['name'] == 'Microsoft.Windows.Common-Controls'
assert dependency['version'] == '6.0.0.0'
assert dependency['publicKeyToken'] == '6595b64144ccf1df'
print('PE resource checks passed: types=3/14/24, one RT_MANIFEST #1, one language, Common Controls v6')

class ActCtx(c.Structure):
    _fields_ = [('size', w.DWORD), ('flags', w.DWORD), ('source', w.LPCWSTR),
                ('architecture', w.WORD), ('language', w.WORD),
                ('assembly_directory', w.LPCWSTR), ('resource', w.LPCWSTR),
                ('application', w.LPCWSTR), ('module', w.HMODULE)]

class AssemblyInfo(c.Structure):
    _fields_ = [('flags', w.DWORD), ('identity_length', w.DWORD),
                ('manifest_path_type', w.DWORD), ('manifest_path_length', w.DWORD),
                ('manifest_time', c.c_longlong), ('policy_path_type', w.DWORD),
                ('policy_path_length', w.DWORD), ('policy_time', c.c_longlong),
                ('metadata_roster_index', w.DWORD), ('manifest_major', w.DWORD),
                ('manifest_minor', w.DWORD), ('policy_major', w.DWORD),
                ('policy_minor', w.DWORD), ('directory_length', w.DWORD),
                ('identity', w.LPCWSTR), ('manifest_path', w.LPCWSTR),
                ('policy_path', w.LPCWSTR), ('directory', w.LPCWSTR),
                ('file_count', w.DWORD)]

kernel = c.WinDLL('kernel32', use_last_error=True)
kernel.CreateActCtxW.argtypes = [c.POINTER(ActCtx)]
kernel.CreateActCtxW.restype = w.HANDLE
kernel.QueryActCtxW.argtypes = [w.DWORD, w.HANDLE, c.c_void_p, w.DWORD,
                               c.c_void_p, c.c_size_t, c.POINTER(c.c_size_t)]
kernel.QueryActCtxW.restype = w.BOOL
kernel.ReleaseActCtx.argtypes = [w.HANDLE]
kernel.ReleaseActCtx.restype = None
context = ActCtx()
context.size = c.sizeof(context)
context.flags = 8  # ACTCTX_FLAG_RESOURCE_NAME_VALID
context.source = str(exe)
context.resource = c.cast(c.c_void_p(1), w.LPCWSTR)
handle = kernel.CreateActCtxW(c.byref(context))
if handle == c.c_void_p(-1).value:
    raise c.WinError(c.get_last_error())
try:
    # Assembly roster #1 is the application; #2 is its Common Controls dependency.
    index = w.DWORD(2)
    needed = c.c_size_t()
    kernel.QueryActCtxW(0, handle, c.byref(index), 3, None, 0, c.byref(needed))
    if c.get_last_error() != 122:  # ERROR_INSUFFICIENT_BUFFER
        raise c.WinError(c.get_last_error())
    buffer = c.create_string_buffer(needed.value)
    if not kernel.QueryActCtxW(0, handle, c.byref(index), 3,
                              buffer, len(buffer), c.byref(needed)):
        raise c.WinError(c.get_last_error())
    info = c.cast(buffer, c.POINTER(AssemblyInfo)).contents
    assert info.identity.startswith('Microsoft.Windows.Common-Controls,'), info.identity
    assert 'version="6.' in info.identity, info.identity
    assert 'publicKeyToken="6595b64144ccf1df"' in info.identity, info.identity
    result = {'exe': str(exe), 'resource_id': 1, 'manifest_languages': [p[0] for p in languages],
              'resource_types': [p[0] for p in types], 'common_controls': dependency,
              'resolved_assembly': info.identity, 'manifest_path': info.manifest_path,
              'assembly_directory': info.directory}
    print(json.dumps(result, ensure_ascii=False, indent=2))
finally:
    kernel.ReleaseActCtx(handle)
