READ 
JUMP.EQ.0,L2
JUMP.GT.0.L0
PRINT "negative"
HALT

l0:
PUSH 3
SUB
JUMP.EQ.0,L1
JUMP.GT.0.L0
Print "Not Divisible by 3"
HALT

L1:
PRINT "Divisible by 3"
HALT    

L2:
PRINT "zero"
HALT