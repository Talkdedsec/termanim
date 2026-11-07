# termanim script: run with `termanim script examples/intro.tm`
# play <seconds> <effect> [text=...] [+ <effect> ...]   layers draw on top of each other
# fade | wipe | dissolve | slide <seconds>             transition into the next play line
fps 30
text TERMANIM

play 3 matrix
dissolve 0.8
play 3 decrypt
fade 0.8
play 4 starfield + neon text=ONLINE
wipe 0.6
play 4 fire + wave text=HOT
slide 0.7
play 4 model-knot
fade 1
play 4 fireworks + shimmer
loop
