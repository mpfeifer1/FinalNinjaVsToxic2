package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   
   public class Trail
   {
      
      public var interpolation:Number;
      
      public var length:int;
      
      public var dots:Array;
      
      public function Trail(param1:Number, param2:Number, param3:int, param4:Number)
      {
         super();
         this.dots = new Array();
         this.length = param3;
         this.interpolation = param4;
         var _loc5_:int = 0;
         while(_loc5_ < param3)
         {
            this.dots.push(new Dot(param1,param2));
            _loc5_++;
         }
      }
      
      public function move(param1:Number, param2:Number) : void
      {
         this.dots[this.dots.length - 1].x = param1;
         this.dots[this.dots.length - 1].y = param2;
      }
      
      public function center(param1:Number, param2:Number) : void
      {
         var _loc3_:int = 0;
         while(_loc3_ < this.dots.length)
         {
            this.dots[_loc3_].x = param1;
            this.dots[_loc3_].y = param2;
            _loc3_++;
         }
      }
      
      public function main() : void
      {
         var _loc1_:* = int(this.length - 2);
         while(_loc1_ > -1)
         {
            this.dots[_loc1_].x -= (this.dots[_loc1_].x - this.dots[_loc1_ + 1].x) * this.interpolation;
            this.dots[_loc1_].y -= (this.dots[_loc1_].y - this.dots[_loc1_ + 1].y) * this.interpolation;
            _loc1_--;
         }
      }
   }
}

