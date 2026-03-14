import os
import logging
import shutil

import riscof.utils as utils
from riscof.pluginTemplate import pluginTemplate

logger = logging.getLogger()


class spike(pluginTemplate):
    __model__ = "spike"
    __version__ = "0.5.0"

    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)

        config = kwargs.get("config")
        if config is None:
            logger.error("Config node for spike missing.")
            raise SystemExit(1)

        self.num_jobs = str(config.get("jobs", 1))
        self.pluginpath = os.path.abspath(config["pluginpath"])
        self.isa_spec = os.path.abspath(config["ispec"])
        self.platform_spec = os.path.abspath(config["pspec"])
        self.spike_exe = os.path.join(
            config.get("PATH", ""), "spike"
        )

    def initialise(self, suite, work_dir, archtest_env):
        self.work_dir = work_dir
        self.suite_dir = suite
        self.compile_cmd = (
            "riscv64-unknown-elf-gcc -march={0} "
            "-static -mcmodel=medany -fvisibility=hidden -nostdlib -nostartfiles -g "
            "-Wl,--no-relax -mno-relax "
            "-T " + self.pluginpath + "/env/link.ld "
            "-I " + self.pluginpath + "/env/ "
            "-I " + archtest_env + " {2} -o {3} {4}"
        )

    def build(self, isa_yaml, platform_yaml):
        ispec = utils.load_yaml(isa_yaml)["hart0"]
        self.xlen = "64" if 64 in ispec["supported_xlen"] else "32"
        self.isa = "rv" + self.xlen
        if "I" in ispec["ISA"]:
            self.isa += "i"
        if "M" in ispec["ISA"]:
            self.isa += "m"
        if "A" in ispec["ISA"]:
            self.isa += "a"
        if "F" in ispec["ISA"]:
            self.isa += "f"
        if "D" in ispec["ISA"]:
            self.isa += "d"
        if "C" in ispec["ISA"]:
            self.isa += "c"
        self.compile_cmd += " -mabi=" + (
            "lp64 " if 64 in ispec["supported_xlen"] else "ilp32 "
        )

        if shutil.which(self.spike_exe) is None:
            logger.error(self.spike_exe + ": not found")
            raise SystemExit(1)

    def runTests(self, testList):
        if os.path.exists(self.work_dir + "/Makefile." + self.name[:-1]):
            os.remove(self.work_dir + "/Makefile." + self.name[:-1])
        make = utils.makeUtil(
            makefilePath=os.path.join(
                self.work_dir, "Makefile." + self.name[:-1]
            )
        )
        make.makeCommand = "make -k -j" + self.num_jobs

        for testname in testList:
            testentry = testList[testname]
            test = testentry["test_path"]
            test_dir = testentry["work_dir"]

            elf = "ref.elf"
            sig_file = os.path.join(
                test_dir, self.name[:-1] + ".signature"
            )
            compile_macros = " -D" + " -D".join(testentry["macros"])
            cmd = self.compile_cmd.format(
                testentry["isa"].lower(), self.xlen, test, elf, compile_macros
            )

            spike_cmd = "{0} --isa={1} +signature={2} +signature-granularity=4 {3}".format(
                self.spike_exe, self.isa + "_zicsr_zifencei", sig_file, elf
            )

            execute = "@cd {0}; {1}; {2};".format(test_dir, cmd, spike_cmd)
            make.add_target(execute)

        make.execute_all(self.work_dir)
