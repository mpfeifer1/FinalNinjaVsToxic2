package com.nitrome.game
{
   public class Score
   {
      
      private static var r:int;
      
      private static var _value:int;
      
      private static var hash:String;
      
      public function Score()
      {
         super();
      }
      
      public static function init() : void
      {
         r = int(Math.random() * 2000000) - 1000000;
         _value = r;
         hash = _value.toString(16);
      }
      
      public static function verify() : Boolean
      {
         return _value.toString(16) == hash;
      }
      
      public static function get value() : int
      {
         return _value - r;
      }
      
      public static function set value(param1:int) : void
      {
         var _loc2_:Boolean = verify();
         r = int(Math.random() * 2000000) - 1000000;
         _value = r + param1;
         if(_loc2_)
         {
            hash = _value.toString(16);
         }
      }
   }
}

