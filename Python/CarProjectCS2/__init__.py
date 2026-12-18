import pygame
import RPi.GPIO as GPIO 
from MotorSettings import *

pygame.init()

screen = pygame.display.set_mode((640, 480))
clock = pygame.time.Clock()

running = True

while running:
    for e in pygame.event.get():
        if e.type == pygame.QUIT:
            running = False
            break
        if e.type == pygame.KEYDOWN:
            if e.key == pygame.K_w:
                Controls.Movement("forward")
            elif e.key == pygame.K_s:
                Controls.Movement("backward")
            elif e.key == pygame.K_a:
                Controls.Rotation("Left")
            elif e.key == pygame.K_d:
                Controls.Rotation("Right")
        elif e.type == pygame.KEYUP:
            if e.key == pygame.K_w or e.key == pygame.K_s:
                Controls.Movement("off")
            elif e.key == pygame.K_a or e.key == pygame.K_d:
                Controls.Rotation("")

    pygame.display.flip()
    clock.tick(60)
quit()
GPIO.cleanup()
