package com.nitrome.game
{
   import flash.display.Stage;
   import flash.events.Event;
   import flash.events.KeyboardEvent;
   
   public class Key
   {
      
      public static var stage:Stage;
      
      private static var initialized:Boolean = false;
      
      private static var keysDown:Array = new Array();
      
      public static var key_pressed:Boolean = false;
      
      public static const NUMBER_0:uint = 48;
      
      public static const NUMBER_1:uint = 49;
      
      public static const NUMBER_2:uint = 50;
      
      public static const NUMBER_3:uint = 51;
      
      public static const NUMBER_4:uint = 52;
      
      public static const NUMBER_5:uint = 53;
      
      public static const NUMBER_6:uint = 54;
      
      public static const NUMBER_7:uint = 55;
      
      public static const NUMBER_8:uint = 56;
      
      public static const NUMBER_9:uint = 57;
      
      public static const A:uint = 65;
      
      public static const B:uint = 66;
      
      public static const C:uint = 67;
      
      public static const D:uint = 68;
      
      public static const E:uint = 69;
      
      public static const F:uint = 70;
      
      public static const G:uint = 71;
      
      public static const H:uint = 72;
      
      public static const I:uint = 73;
      
      public static const J:uint = 74;
      
      public static const K:uint = 75;
      
      public static const L:uint = 76;
      
      public static const M:uint = 77;
      
      public static const N:uint = 78;
      
      public static const O:uint = 79;
      
      public static const P:uint = 80;
      
      public static const Q:uint = 81;
      
      public static const R:uint = 82;
      
      public static const S:uint = 83;
      
      public static const T:uint = 84;
      
      public static const U:uint = 85;
      
      public static const V:uint = 86;
      
      public static const W:uint = 87;
      
      public static const X:uint = 88;
      
      public static const Y:uint = 89;
      
      public static const Z:uint = 90;
      
      public function Key()
      {
         super();
      }
      
      public static function init(param1:Stage) : *
      {
         if(!initialized)
         {
            stage = param1;
            stage.addEventListener(KeyboardEvent.KEY_DOWN,keyPressed);
            stage.addEventListener(KeyboardEvent.KEY_UP,keyReleased);
            stage.addEventListener(Event.DEACTIVATE,clearKeys);
            initialized = true;
         }
      }
      
      private static function clearKeys(param1:Event) : void
      {
         keysDown = new Array();
         key_pressed = false;
      }
      
      public static function forceClearKeys() : void
      {
         keysDown = new Array();
         key_pressed = false;
      }
      
      private static function keyPressed(param1:KeyboardEvent) : void
      {
         keysDown[param1.keyCode] = true;
         key_pressed = true;
      }
      
      private static function keyReleased(param1:KeyboardEvent) : void
      {
         keysDown[param1.keyCode] = false;
         key_pressed = false;
      }
      
      public static function isDown(param1:uint) : Boolean
      {
         if(!initialized)
         {
            throw new Error("Key class has yet been initialized.");
         }
         return Boolean(keysDown[param1]);
      }
   }
}

