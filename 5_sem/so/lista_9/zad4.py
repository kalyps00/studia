import glob

vmsize = vmrss = 0

for path in glob.glob("/proc/[0-9]*/status"):
    try:
        with open(path) as f:
            for line in f:
                if line.startswith("VmSize:"):
                    vmsize += int(line.split()[1])
                elif line.startswith("VmRSS:"):
                    vmrss += int(line.split()[1])
    except OSError:
        pass

print(f"VmSize: {vmsize} kB ({vmsize / 1024:.1f} MiB)")
print(f"VmRSS:  {vmrss} kB ({vmrss / 1024:.1f} MiB)")
