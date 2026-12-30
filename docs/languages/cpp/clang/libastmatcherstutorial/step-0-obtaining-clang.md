# Tutorial for building tools using LibTooling and LibASTMatchers: Step 0: Obtaining Clang

As Clang is part of the LLVM project, you'll need to download LLVM's
source code first. Both Clang and LLVM are in the same git repository,
under different directories. For further information, see the [getting
started guide](https://llvm.org/docs/GettingStarted.html).

```console
mkdir ~/clang-llvm && cd ~/clang-llvm
git clone https://github.com/llvm/llvm-project.git
```

Next you need to obtain the CMake build system and Ninja build tool.

```console
cd ~/clang-llvm
git clone https://github.com/martine/ninja.git
cd ninja
git checkout release
./configure.py --bootstrap
sudo cp ninja /usr/bin/

cd ~/clang-llvm
git clone https://gitlab.kitware.com/cmake/cmake.git
cd cmake
git checkout next
./bootstrap
make
sudo make install
```

Okay. Now we'll build Clang!

```console
cd ~/clang-llvm
mkdir build && cd build
cmake -G Ninja ../llvm-project/llvm -DLLVM_ENABLE_PROJECTS="clang;clang-tools-extra" -DCMAKE_BUILD_TYPE=Release -DLLVM_BUILD_TESTS=ON
ninja
ninja check       # Test LLVM only.
ninja clang-test  # Test Clang only.
ninja install
```

And we're live.

All of the tests should pass.

Finally, we want to set Clang as its own compiler.

```console
cd ~/clang-llvm/build
ccmake ../llvm-project/llvm
```

The second command will bring up a GUI for configuring Clang. You need
to set the entry for `CMAKE_CXX_COMPILER`. Press `'t'` to turn on
advanced mode. Scroll down to `CMAKE_CXX_COMPILER`, and set it to
`/usr/bin/clang++`, or wherever you installed it. Press `'c'` to
configure, then `'g'` to generate CMake's files.

Finally, run ninja one last time, and you're done.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LibASTMatchersTutorial.html. Licence: Apache-2.0 with LLVM exceptions.
