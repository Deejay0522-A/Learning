import RPi.GPIO as GPIO #type: ignore
from gpiozero import Servo # type: ignore
from gpiozero.pins.pigpio import PiGPIOFactory # type: ignore
import json
import os
from pathlib import Path

GPIO.setmode(GPIO.BCM)


class Pin():
    def __init__(self, pinNum):
        self.state = False
        self.pinNum = pinNum
        GPIO.setup(pinNum, GPIO.OUT)
        GPIO.output(pinNum, GPIO.LOW)
        pass
    def ChangeState(self, newState):
        if newState:
            self.state = True
            GPIO.output(self.pinNum, GPIO.HIGH)
        else:
            self.state = False
            GPIO.output(self.pinNum, GPIO.LOW)

in1 = Pin(16)
in2 = Pin(20)
in3 = Pin(21)
in4 = Pin(26)

my_factory = PiGPIOFactory()
servo = Servo(4, pin_factory = my_factory)

class Controls():
    #create functions
    @staticmethod
    def ThrottleControl(pwr: int, ctrl: bool):
        if pwr >= 100:
            pwr = 100
            return pwr
        if ctrl:
            pwr += 1
            print("throttle up")
        elif not ctrl:
            pwr -= 1
            print("throttle down")
        stopper.sleep(0.1)
        return pwr
    
    @staticmethod
    def Movement(dir: str):
        if dir.lower() == 'forward':
            in4.ChangeState(True)
            in2.ChangeState(True)
            
        elif dir.lower() == 'backward':
            in3.ChangeState(True)
            in1.ChangeState(True)
        
        else:
            in1.ChangeState(False)
            in2.ChangeState(False)
            in3.ChangeState(False)
            in4.ChangeState(False)

        print(in1,in2,in3,in4) 
    
    @staticmethod
    def Rotation(dir):
        print("rudder change")

        if dir == "Left":
            servo.value = 0.4
        elif dir == "Right":
            servo.value = -0.4
        elif not dir:
            servo.value = 0
