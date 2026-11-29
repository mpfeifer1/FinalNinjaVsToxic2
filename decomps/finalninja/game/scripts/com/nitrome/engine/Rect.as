package com.nitrome.engine
{
   import flash.display.Graphics;
   
   public class Rect
   {
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public var width:Number;
      
      public var height:Number;
      
      public var cx:Number;
      
      public var cy:Number;
      
      public var x:Number;
      
      public var y:Number;
      
      public function Rect(param1:Number = 0, param2:Number = 0, param3:Number = 0, param4:Number = 0)
      {
         super();
         this.x = param1;
         this.y = param2;
         this.width = param3;
         this.height = param4;
      }
      
      public static function oppositeSide(param1:Number) : Number
      {
         if(param1 == UP)
         {
            return DOWN;
         }
         if(param1 == RIGHT)
         {
            return LEFT;
         }
         if(param1 == DOWN)
         {
            return UP;
         }
         if(param1 == LEFT)
         {
            return RIGHT;
         }
         return 0;
      }
      
      public static function boundingBox(param1:Number, param2:Number, param3:Number, param4:Number) : Rect
      {
         return new Rect(Math.min(param1,param3),Math.min(param2,param4),Math.abs(param1 - param3),Math.abs(param2 - param4));
      }
      
      public function intersectsCircle(param1:Number, param2:Number, param3:Number) : Boolean
      {
         var _loc4_:Number = param1;
         var _loc5_:Number = param2;
         if(_loc4_ < this.x)
         {
            _loc4_ = this.x;
         }
         if(_loc4_ > this.x + this.width - 1)
         {
            _loc4_ = this.x + this.width - 1;
         }
         if(_loc5_ < this.y)
         {
            _loc5_ = this.y;
         }
         if(_loc5_ > this.y + this.height - 1)
         {
            _loc5_ = this.y + this.height - 1;
         }
         return (param1 - _loc4_) * (param1 - _loc4_) + (param2 - _loc5_) * (param2 - _loc5_) < param3 * param3;
      }
      
      public function toString() : String
      {
         return "(x:" + this.x + " y:" + this.y + " width:" + this.width + " height:" + this.height + ")";
      }
      
      public function getCorners(param1:Array) : Array
      {
         param1[0].x = this.x;
         param1[0].y = this.y;
         param1[1].x = this.x + this.width - 1;
         param1[1].y = this.y;
         param1[2].x = this.x + this.width - 1;
         param1[2].y = this.y + this.height - 1;
         param1[3].x = this.x;
         param1[3].y = this.y + this.height - 1;
         return param1;
      }
      
      public function intersection(param1:Rect) : Rect
      {
         return new Rect(Math.max(this.x,param1.x),Math.max(this.y,param1.y),Math.abs(Math.max(this.x,param1.x) - Math.min(this.x + this.width,param1.x + param1.width)),Math.abs(Math.max(this.y,param1.y) - Math.min(this.y + this.height,param1.y + param1.height)));
      }
      
      public function draw(param1:Graphics) : void
      {
         param1.drawRect(this.x,this.y,this.width,this.height);
      }
      
      public function resize(param1:Number, param2:Number, param3:Number, param4:Number) : *
      {
         this.x = param1;
         this.y = param2;
         this.width = param3;
         this.height = param4;
      }
      
      public function intersects(param1:Rect) : Boolean
      {
         return !(this.x > param1.x + (param1.width - 1) || this.x + (this.width - 1) < param1.x || this.y > param1.y + (param1.height - 1) || this.y + (this.height - 1) < param1.y);
      }
      
      public function inside(param1:Rect) : *
      {
         return this.x + (this.width - 1) < param1.x + param1.width && this.y + (this.height - 1) < param1.y + param1.height && this.x >= param1.x && this.y >= param1.y;
      }
      
      public function sideOf(param1:Number, param2:Number) : int
      {
         this.cx = this.x + this.width * 0.5;
         this.cy = this.y + this.height * 0.5;
         if(param1 == this.cx && param2 == this.cy)
         {
            return 2;
         }
         var _loc3_:Number = param1 - this.cx;
         var _loc4_:Number = param2 - this.cy;
         if(param1 > this.cx && param2 > this.cy && Math.abs(_loc4_) < Math.abs(_loc3_))
         {
            return 2;
         }
         if(param1 > this.cx && param2 > this.cy && Math.abs(_loc4_) > Math.abs(_loc3_))
         {
            return 4;
         }
         if(param1 < this.cx && param2 > this.cy && Math.abs(_loc4_) > Math.abs(_loc3_))
         {
            return 4;
         }
         if(param1 < this.cx && param2 > this.cy && Math.abs(_loc4_) < Math.abs(_loc3_))
         {
            return 8;
         }
         if(param1 < this.cx && param2 < this.cy && Math.abs(_loc4_) < Math.abs(_loc3_))
         {
            return 8;
         }
         if(param1 < this.cx && param2 < this.cy && Math.abs(_loc4_) > Math.abs(_loc3_))
         {
            return 1;
         }
         if(param1 > this.cx && param2 < this.cy && Math.abs(_loc4_) > Math.abs(_loc3_))
         {
            return 1;
         }
         if(param1 > this.cx && param2 < this.cy && Math.abs(_loc4_) < Math.abs(_loc3_))
         {
            return 2;
         }
         if(param2 == this.cy && param1 > this.cx)
         {
            return 2;
         }
         if(param1 == this.cx && param2 > this.cy)
         {
            return 4;
         }
         if(param2 == this.cy && param1 < this.cx)
         {
            return 8;
         }
         if(param1 == this.cx && param2 < this.cy)
         {
            return 1;
         }
         if(_loc3_ == Math.abs(_loc3_) && _loc4_ == -Math.abs(_loc4_))
         {
            return 2;
         }
         if(_loc4_ == Math.abs(_loc4_) && _loc3_ == Math.abs(_loc3_))
         {
            return 4;
         }
         if(_loc4_ == Math.abs(_loc4_) && _loc3_ == -Math.abs(_loc3_))
         {
            return 8;
         }
         if(_loc4_ == -Math.abs(_loc4_) && _loc3_ == -Math.abs(_loc3_))
         {
            return 1;
         }
         return 0;
      }
      
      public function contains(param1:Number, param2:Number) : Boolean
      {
         return param1 >= this.x && param2 >= this.y && param1 < this.x + this.width && param2 < this.y + this.height;
      }
   }
}

