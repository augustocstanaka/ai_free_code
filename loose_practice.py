import sys

print(sys.version)       # Python version
print(sys.executable)    # Python interpreter path
print(sys.__name__)      # Module name: 'sys'
print(dir(sys))          # Names available in the module







# help(sys._is_immortal)

#what is is_immortal?

#How can I know what is is_immortal?

print(sys._is_immortal)  # Check if the interpreter is immortal (internal use)
