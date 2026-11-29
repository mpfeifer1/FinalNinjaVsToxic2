package com.nitrome.engine
{
   import flash.display.Graphics;
   
   public class Line
   {
      
      public var vy:Number;
      
      public var ry:Number;
      
      public var vx:Number;
      
      public var ly:Number;
      
      public var lx:Number;
      
      public var dx:Number;
      
      public var rx:Number;
      
      public var len:Number;
      
      public var theta:Number;
      
      public var a:Dot;
      
      public var b:Dot;
      
      public var dy:Number;
      
      public function Line(param1:Dot, param2:Dot)
      {
         super();
         this.a = param1;
         this.b = param2;
         this.updateLine();
      }
      
      public static function perP(param1:Object, param2:Object) : Number
      {
         return param1.vx * param2.vy - param1.vy * param2.vx;
      }
      
      public static function intersects(param1:Object, param2:Object) : Boolean
      {
         var _loc3_:* = {
            "vx":param2.a.x - param1.a.x,
            "vy":param2.a.y - param1.a.y
         };
         var _loc4_:* = perP(_loc3_,param2);
         var _loc5_:* = perP(param1,param2);
         var _loc6_:* = _loc4_ / _loc5_;
         var _loc7_:* = _loc5_ / _loc4_;
         return _loc6_ >= 0 && _loc6_ <= 1 && _loc7_ >= 0 && _loc7_ <= 1;
      }
      
      public static function intersectionPoint(param1:Object, param2:Object) : Object
      {
         var _loc3_:* = {
            "vx":param2.a.x - param1.a.x,
            "vy":param2.a.y - param1.a.y
         };
         var _loc4_:* = perP(_loc3_,param2) / perP(param1,param2);
         var _loc5_:* = {};
         _loc5_.x = param1.a.x + param1.vx * _loc4_;
         _loc5_.y = param1.a.y + param1.vy * _loc4_;
         return _loc5_;
      }
      
      public static function dot(param1:Object, param2:Object) : Number
      {
         return param1.vx * param2.vx + param1.vy * param2.vy;
      }
      
      public static function miniPerP(param1:Object, param2:Object) : Number
      {
         return param1.dx * param2.dy - param1.dy * param2.dx;
      }
      
      public static function normal(param1:Object, param2:Object) : Object
      {
         var _loc3_:* = {
            "x":param1.x - param2.x,
            "y":param1.y - param2.y
         };
         var _loc4_:* = _loc3_.length;
         _loc3_.x /= _loc4_;
         _loc3_.y /= _loc4_;
         return _loc3_;
      }
      
      public static function projection(param1:Line, param2:Line) : Line
      {
         var _loc3_:* = Line.dot(param1,param2);
         return new Line(new Dot(0,0),new Dot(param1.dx * _loc3_,param1.dy * _loc3_));
      }
      
      public function atan2() : Number
      {
         this.theta = Math.atan2(this.vy,this.vx);
         return this.theta;
      }
      
      public function rotateB(param1:Number) : void
      {
         param1 += this.atan2();
         this.theta = param1;
         this.a.x = this.b.x + Math.cos(param1) * this.len;
         this.a.y = this.b.y + Math.sin(param1) * this.len;
         this.updateLine();
      }
      
      public function proximity(param1:Number, param2:Number, param3:Number) : *
      {
         var _loc10_:Number = NaN;
         var _loc11_:Number = NaN;
         var _loc12_:Number = NaN;
         var _loc13_:* = undefined;
         var _loc4_:Dot = new Dot(param1,param2);
         var _loc5_:Line = this;
         var _loc6_:Number = _loc4_.x - this.a.x;
         var _loc7_:Number = _loc4_.y - this.a.y;
         var _loc8_:Number = dot(_loc5_,_loc5_);
         var _loc9_:Number = _loc6_ * _loc5_.vx + _loc7_ * _loc5_.vy;
         if(_loc9_ < 0)
         {
            if(Util.proximity(this.a.x,this.a.y,_loc4_.x,_loc4_.y,param3))
            {
               return true;
            }
         }
         else if(_loc9_ > _loc8_)
         {
            if(Util.proximity(this.b.x,this.b.y,_loc4_.x,_loc4_.y,param3))
            {
               return true;
            }
         }
         else if(_loc9_ >= 0 && _loc9_ <= _loc8_)
         {
            _loc10_ = _loc6_ * -_loc5_.lx + _loc7_ * -_loc5_.ly;
            _loc11_ = _loc10_ * _loc5_.lx;
            _loc12_ = _loc10_ * _loc5_.ly;
            _loc13_ = _loc11_ * _loc11_ + _loc12_ * _loc12_;
            if(param3 * param3 - _loc13_ >= 0)
            {
               return true;
            }
         }
         return false;
      }
      
      public function updateLine() : void
      {
         this.vx = this.b.x - this.a.x;
         this.vy = this.b.y - this.a.y;
         this.len = Math.sqrt(this.vx * this.vx + this.vy * this.vy);
         if(this.len > 0)
         {
            this.dx = this.vx / this.len;
            this.dy = this.vy / this.len;
         }
         else
         {
            this.dx = 0;
            this.dy = 0;
         }
         this.rx = -this.dy;
         this.ry = this.dx;
         this.lx = this.dy;
         this.ly = -this.dx;
      }
      
      public function draw(param1:Graphics) : void
      {
         param1.moveTo(this.a.x,this.a.y);
         param1.lineTo(this.b.x,this.b.y);
      }
      
      public function toString() : String
      {
         return "a:(" + this.a.x + "," + this.a.y + ") b:(" + this.b.x + "," + this.b.y + ")";
      }
      
      public function copy() : Line
      {
         return new Line(new Dot(this.a.x,this.a.y),new Dot(this.b.x,this.b.y));
      }
      
      public function lerp(param1:Number) : Object
      {
         return {
            "x":this.b.x + (this.a.x - this.b.x) * param1,
            "y":this.b.y + (this.a.y - this.b.y) * param1
         };
      }
      
      public function rotateA(param1:Number) : void
      {
         param1 += this.atan2();
         this.theta = param1;
         this.b.x = this.a.x + Math.cos(param1) * this.len;
         this.b.y = this.a.y + Math.sin(param1) * this.len;
         this.updateLine();
      }
   }
}

