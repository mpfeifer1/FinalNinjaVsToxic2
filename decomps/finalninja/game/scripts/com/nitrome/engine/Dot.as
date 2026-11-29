package com.nitrome.engine
{
   public class Dot
   {
      
      public var iy:Number;
      
      public var x:Number;
      
      public var y:Number;
      
      public var ix:Number;
      
      public function Dot(param1:Number = 0, param2:Number = 0)
      {
         super();
         this.x = this.ix = param1;
         this.y = this.iy = param2;
      }
      
      public function mul(param1:Number) : *
      {
         this.x *= param1;
         this.y *= param1;
      }
      
      public function pin() : void
      {
         this.x = this.ix;
         this.y = this.iy;
      }
   }
}

