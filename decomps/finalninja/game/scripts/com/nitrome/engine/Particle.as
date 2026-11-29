package com.nitrome.engine
{
   public class Particle extends Dot
   {
      
      public var px:Number;
      
      public var py:Number;
      
      public var temp_x:Number;
      
      public var temp_y:Number;
      
      public function Particle(param1:Number, param2:Number)
      {
         super(param1,param2);
         this.px = this.temp_x = param1;
         this.py = this.temp_y = param2;
      }
      
      public function reverse(param1:Number) : void
      {
         var _loc2_:Number = this.px - x;
         var _loc3_:Number = this.py - y;
         this.addVelocity(_loc2_ * param1,_loc3_ * param1);
      }
      
      public function copy() : Particle
      {
         var _loc1_:* = new Particle(x,y);
         _loc1_.px = this.px;
         _loc1_.py = this.py;
         return _loc1_;
      }
      
      public function speed() : Number
      {
         return Math.sqrt((x - this.px) * (x - this.px) + (y - this.py) * (y - this.py));
      }
      
      public function getLine() : Line
      {
         return new Line(new Dot(this.px,this.py),this);
      }
      
      public function setPosition(param1:Number, param2:Number) : void
      {
         this.x = this.px = this.temp_x = ix = param1;
         this.y = this.py = this.temp_y = iy = param2;
      }
      
      public function toString() : String
      {
         return "(" + x + "," + y + ") " + x + "," + y;
      }
      
      public function xspeed() : Number
      {
         return x - this.px;
      }
      
      override public function pin() : void
      {
         x = this.px = this.temp_x = ix;
         y = this.py = this.temp_y = iy;
      }
      
      public function pinTo(param1:Number, param2:Number) : void
      {
         this.x = ix = this.px = this.temp_x = param1;
         this.y = iy = this.py = this.temp_y = param2;
      }
      
      public function verlet(param1:Number, param2:Number, param3:Number) : void
      {
         this.temp_x = x;
         this.temp_y = y;
         x += param3 * (x - this.px) + param1;
         y += param3 * (y - this.py) + param2;
         this.px = this.temp_x;
         this.py = this.temp_y;
      }
      
      public function yspeed() : Number
      {
         return y - this.py;
      }
      
      public function addVelocity(param1:Number, param2:Number) : void
      {
         this.px -= param1;
         this.py -= param2;
      }
   }
}

