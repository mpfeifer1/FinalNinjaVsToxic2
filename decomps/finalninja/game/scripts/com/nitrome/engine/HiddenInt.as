package com.nitrome.engine
{
   public class HiddenInt
   {
      
      private var r:int;
      
      private var _value:int;
      
      public function HiddenInt(param1:int = 0)
      {
         super();
         this.r = int(Math.random() * 2000000) - 1000000;
         this._value = this.r + param1;
      }
      
      public function set value(param1:int) : void
      {
         this.r = int(Math.random() * 2000000) - 1000000;
         this._value = this.r + param1;
      }
      
      public function get value() : int
      {
         return this._value - this.r;
      }
   }
}

